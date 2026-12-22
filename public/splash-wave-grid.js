// Interactive, theme-aware Wave Grid canvas background for #app-splash.
// Single self-hosted script used both on the main thread and as a dedicated
// Web Worker (via OffscreenCanvas) so animation stays silky smooth while the
// app loads. Satisfies Tauri's strict `default-src 'self'` CSP.
(function () {
  var DEFAULTS = {
    tiltDeg: 50,
    fog: 0.2,
    angleDeg: 0,
    density: 1.0,
    frequency: 1.0,
    speed: 1.0,
    cols: 62,
    rows: 44,
    spacing: 1.0,
    camDist: 20,
    focalScale: 0.95,
    maxAlphaDark: 0.8,
    maxAlphaLight: 0.62,
    crestMix: 0.28,
    hoverMix: 0.75,
    swellScale: 1.0,
  };

  function clamp(val, min, max) {
    return val < min ? min : val > max ? max : val;
  }

  function parseCssColor(raw, fallback) {
    if (typeof raw !== 'string') return fallback;
    var s = raw.trim();
    if (!s) return fallback;

    if (s[0] === '#') {
      var hex = s.slice(1);
      if (hex.length === 3) {
        hex = hex[0] + hex[0] + hex[1] + hex[1] + hex[2] + hex[2];
      }
      if (/^[0-9a-f]{6}$/i.test(hex)) {
        return [
          parseInt(hex.slice(0, 2), 16),
          parseInt(hex.slice(2, 4), 16),
          parseInt(hex.slice(4, 6), 16),
        ];
      }
      return fallback;
    }

    var m = s.match(/^rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)/i);
    if (m) {
      return [
        clamp(Math.round(Number(m[1])), 0, 255),
        clamp(Math.round(Number(m[2])), 0, 255),
        clamp(Math.round(Number(m[3])), 0, 255),
      ];
    }

    return fallback;
  }

  function blendRgb(a, b, t) {
    var k = clamp(t, 0, 1);
    return [
      Math.round(a[0] + (b[0] - a[0]) * k),
      Math.round(a[1] + (b[1] - a[1]) * k),
      Math.round(a[2] + (b[2] - a[2]) * k),
    ];
  }

  function projectPoint(wx, wy, wz, width, height, opts) {
    var o = opts || DEFAULTS;
    var theta = ((o.tiltDeg != null ? o.tiltDeg : DEFAULTS.tiltDeg) * Math.PI) / 180;
    var cosT = Math.cos(theta);
    var sinT = Math.sin(theta);
    var camDist = o.camDist != null ? o.camDist : DEFAULTS.camDist;
    var focal = height * (o.focalScale != null ? o.focalScale : DEFAULTS.focalScale);

    var camY = camDist * sinT;
    var camZ = -camDist * cosT;
    var ry = wy - camY;
    var rz = wz - camZ;

    var cy = ry * cosT + rz * sinT;
    var cz = -ry * sinT + rz * cosT;
    if (cz <= 0.5) return null;

    var sx = width * 0.5 + (wx / cz) * focal;
    var sy = height * 0.5 - (cy / cz) * focal;
    return { x: sx, y: sy, depth: cz, focal: focal };
  }

  function rayPlaneHit(nx, ny, width, height, opts) {
    var o = opts || DEFAULTS;
    var theta = ((o.tiltDeg != null ? o.tiltDeg : DEFAULTS.tiltDeg) * Math.PI) / 180;
    var cosT = Math.cos(theta);
    var sinT = Math.sin(theta);
    var camDist = o.camDist != null ? o.camDist : DEFAULTS.camDist;
    var focal = height * (o.focalScale != null ? o.focalScale : DEFAULTS.focalScale);

    var camY = camDist * sinT;
    var camZ = -camDist * cosT;

    var dxCam = ((nx - 0.5) * width) / focal;
    var dyCam = -((ny - 0.5) * height) / focal;
    var dzCam = 1;

    var dyWorld = dyCam * cosT - dzCam * sinT;
    var dzWorld = dyCam * sinT + dzCam * cosT;
    if (Math.abs(dyWorld) < 1e-5) return null;

    var t = -camY / dyWorld;
    if (t <= 0) return null;

    return {
      x: dxCam * t,
      z: camZ + dzWorld * t,
    };
  }

  function resolveOpts(overrides) {
    var density =
      overrides && overrides.density != null ? clamp(overrides.density, 0.4, 2.5) : DEFAULTS.density;
    var baseCols = overrides && overrides.cols != null ? overrides.cols : DEFAULTS.cols;
    var baseRows = overrides && overrides.rows != null ? overrides.rows : DEFAULTS.rows;
    var baseSpacing =
      overrides && overrides.spacing != null ? overrides.spacing : DEFAULTS.spacing;
    return {
      tiltDeg: overrides && overrides.tiltDeg != null ? overrides.tiltDeg : DEFAULTS.tiltDeg,
      fog: overrides && overrides.fog != null ? overrides.fog : DEFAULTS.fog,
      angleDeg: overrides && overrides.angleDeg != null ? overrides.angleDeg : DEFAULTS.angleDeg,
      density: density,
      frequency:
        overrides && overrides.frequency != null ? overrides.frequency : DEFAULTS.frequency,
      speed: overrides && overrides.speed != null ? overrides.speed : DEFAULTS.speed,
      cols: Math.round(baseCols * density),
      rows: Math.round(baseRows * density),
      spacing: baseSpacing / density,
      camDist: overrides && overrides.camDist != null ? overrides.camDist : DEFAULTS.camDist,
      focalScale:
        overrides && overrides.focalScale != null ? overrides.focalScale : DEFAULTS.focalScale,
      maxAlphaDark:
        overrides && overrides.maxAlphaDark != null
          ? overrides.maxAlphaDark
          : DEFAULTS.maxAlphaDark,
      maxAlphaLight:
        overrides && overrides.maxAlphaLight != null
          ? overrides.maxAlphaLight
          : DEFAULTS.maxAlphaLight,
      crestMix: overrides && overrides.crestMix != null ? overrides.crestMix : DEFAULTS.crestMix,
      hoverMix: overrides && overrides.hoverMix != null ? overrides.hoverMix : DEFAULTS.hoverMix,
      swellScale:
        overrides && overrides.swellScale != null ? overrides.swellScale : DEFAULTS.swellScale,
    };
  }

  /** Shared renderer used by both the OffscreenCanvas worker and main-thread fallback. */
  function createRenderer(canvas, ctx, init) {
    var opts = resolveOpts(init.opts);
    var width = Math.max(1, init.width || 1);
    var height = Math.max(1, init.height || 1);
    var dpr = Math.min(init.dpr || 1, 2);
    var colors = init.colors;
    var reducedMotion = Boolean(init.reducedMotion);
    var isConnected = init.isConnected || function () { return true; };

    var pointerTarget = { x: 0, z: 0, strength: 0 };
    var pointer = { x: 0, z: 0, strength: 0 };
    var rafId = 0;
    var stopped = false;
    var startMs = typeof performance !== 'undefined' ? performance.now() : Date.now();
    var reqFrame =
      typeof requestAnimationFrame === 'function'
        ? requestAnimationFrame
        : function (cb) { return setTimeout(function () { cb(Date.now()); }, 16); };
    var cancelFrame =
      typeof cancelAnimationFrame === 'function' ? cancelAnimationFrame : clearTimeout;

    function applySize(w, h, nextDpr) {
      width = Math.max(1, w || 1);
      height = Math.max(1, h || 1);
      dpr = Math.min(nextDpr || 1, 2);
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    }

    function drawFrame(timeSec) {
      if (stopped || !isConnected()) {
        stop();
        return;
      }

      ctx.clearRect(0, 0, width, height);

      pointer.x += (pointerTarget.x - pointer.x) * 0.1;
      pointer.z += (pointerTarget.z - pointer.z) * 0.1;
      pointer.strength += (pointerTarget.strength - pointer.strength) * 0.08;

      var halfCols = (opts.cols - 1) * 0.5;
      var halfRows = (opts.rows - 1) * 0.5;
      var maxAlpha = colors.isDark ? opts.maxAlphaDark : opts.maxAlphaLight;
      var minDepth = 4;
      var fogRange = 36;
      var angleRad = (opts.angleDeg * Math.PI) / 180;
      var cosA = Math.cos(angleRad);
      var sinA = Math.sin(angleRad);
      var freq = opts.frequency;

      for (var r = opts.rows - 1; r >= 0; r--) {
        var wz = (r - halfRows) * opts.spacing;
        for (var c = 0; c < opts.cols; c++) {
          var wx = (c - halfCols) * opts.spacing;

          var ax = wx * cosA - wz * sinA;
          var az = wx * sinA + wz * cosA;
          var wave =
            Math.sin(ax * 0.24 * freq + timeSec * 1.15) * 0.95 +
            Math.cos(az * 0.22 * freq - timeSec * 0.9) * 0.85 +
            Math.sin((ax + az) * 0.14 * freq + timeSec * 0.65) * 0.45;

          var swell = 0;
          var hoverMix = 0;
          if (pointer.strength > 0.01) {
            var pdx = wx - pointer.x;
            var pdz = wz - pointer.z;
            var dist2 = pdx * pdx + pdz * pdz;
            var falloff = Math.exp(-dist2 / 28);
            var dist = Math.sqrt(dist2);
            swell =
              falloff *
              pointer.strength *
              opts.swellScale *
              (2.4 + 0.55 * Math.sin(dist * 1.1 - timeSec * 4.5));
            hoverMix = clamp(falloff * pointer.strength * 1.15, 0, 1);
          }

          var wy = wave + swell;
          var proj = projectPoint(wx, wy, wz, width, height, opts);
          if (!proj) continue;
          if (proj.x < -8 || proj.x > width + 8 || proj.y < -8 || proj.y > height + 8) continue;

          var normDepth = Math.max(0, (proj.depth - minDepth) / fogRange);
          var fogFade = Math.exp(-normDepth * normDepth * opts.fog * 2.2);
          var horizonFade = clamp((proj.y - height * 0.08) / (height * 0.28), 0, 1);
          var alpha = fogFade * horizonFade * maxAlpha;
          if (alpha < 0.012) continue;

          var radius = clamp((proj.focal * 0.062) / proj.depth, 0.75, 3.4);
          var crestMix = clamp((wave + 2.25) / 4.5, 0, 1) * opts.crestMix;
          var mix = clamp(crestMix + hoverMix * opts.hoverMix, 0, 0.9);
          var rgb = blendRgb(colors.fg, colors.primary, mix);

          ctx.fillStyle =
            'rgba(' + rgb[0] + ',' + rgb[1] + ',' + rgb[2] + ',' + alpha.toFixed(3) + ')';
          ctx.beginPath();
          ctx.arc(proj.x, proj.y, radius, 0, Math.PI * 2);
          ctx.fill();
        }
      }
    }

    function tick(now) {
      if (stopped) return;
      drawFrame((now - startMs) * 0.001 * opts.speed);
      if (!stopped) rafId = reqFrame(tick);
    }

    function stop() {
      if (stopped) return;
      stopped = true;
      if (rafId) {
        cancelFrame(rafId);
        rafId = 0;
      }
    }

    applySize(width, height, dpr);
    drawFrame(0);
    if (!reducedMotion) {
      rafId = reqFrame(tick);
    }

    return {
      resize: function (w, h, nextDpr) {
        applySize(w, h, nextDpr);
        if (reducedMotion) drawFrame(0);
      },
      setColors: function (nextColors) {
        colors = nextColors;
        if (reducedMotion) drawFrame(0);
      },
      setPointer: function (nx, ny, active) {
        if (!active) {
          pointerTarget.strength = 0;
          return;
        }
        var hit = rayPlaneHit(nx, ny, width, height, opts);
        if (hit) {
          pointerTarget.x = hit.x;
          pointerTarget.z = hit.z;
          pointerTarget.strength = 1;
        }
      },
      stop: stop,
    };
  }

  // Dedicated Web Worker entry point
  var isWorker =
    typeof WorkerGlobalScope !== 'undefined' && typeof self !== 'undefined' && self instanceof WorkerGlobalScope;

  if (isWorker) {
    var workerRenderer = null;
    self.onmessage = function (ev) {
      var msg = ev.data;
      if (!msg || !msg.type) return;
      if (msg.type === 'init') {
        var wCtx = msg.canvas && msg.canvas.getContext ? msg.canvas.getContext('2d') : null;
        if (!wCtx) return;
        workerRenderer = createRenderer(msg.canvas, wCtx, {
          opts: msg.opts,
          width: msg.width,
          height: msg.height,
          dpr: msg.dpr,
          colors: msg.colors,
          reducedMotion: msg.reducedMotion,
        });
      } else if (msg.type === 'resize' && workerRenderer) {
        workerRenderer.resize(msg.width, msg.height, msg.dpr);
      } else if (msg.type === 'theme' && workerRenderer) {
        workerRenderer.setColors(msg.colors);
      } else if (msg.type === 'pointer' && workerRenderer) {
        workerRenderer.setPointer(msg.nx, msg.ny, msg.active);
      } else if (msg.type === 'stop') {
        if (workerRenderer) {
          workerRenderer.stop();
          workerRenderer = null;
        }
      }
    };
    return;
  }

  // Main-thread entry point
  function readThemeColors() {
    var isDark = document.documentElement.classList.contains('dark');
    var style = window.getComputedStyle(document.documentElement);
    var fgFallback = isDark ? [244, 244, 245] : [24, 24, 27];
    var primaryFallback = isDark ? [59, 130, 246] : [37, 99, 235];
    return {
      fg: parseCssColor(style.getPropertyValue('--foreground'), fgFallback),
      primary: parseCssColor(style.getPropertyValue('--primary'), primaryFallback),
      isDark: isDark,
    };
  }

  function start(canvas, overrides, trackSplashMode) {
    if (!canvas) return function () {};
    var opts = resolveOpts(overrides);
    var reducedMotion =
      typeof window.matchMedia === 'function' &&
      window.matchMedia('(prefers-reduced-motion: reduce)').matches;

    function getSize() {
      var rect = canvas.getBoundingClientRect();
      return {
        width: Math.max(1, rect.width || window.innerWidth || 1),
        height: Math.max(1, rect.height || window.innerHeight || 1),
        dpr: Math.min(window.devicePixelRatio || 1, 2),
      };
    }

    var worker = null;
    var renderer = null;
    var size = getSize();
    var colors = readThemeColors();

    // Prefer dedicated Worker + OffscreenCanvas so app boot never stalls frames.
    if (
      typeof Worker === 'function' &&
      typeof canvas.transferControlToOffscreen === 'function'
    ) {
      try {
        var offscreen = canvas.transferControlToOffscreen();
        worker = new Worker('/splash-wave-grid.js');
        worker.postMessage(
          {
            type: 'init',
            canvas: offscreen,
            opts: opts,
            width: size.width,
            height: size.height,
            dpr: size.dpr,
            colors: colors,
            reducedMotion: reducedMotion,
          },
          [offscreen],
        );
        if (trackSplashMode) window.__SANDBOX_IT_SPLASH_MODE__ = 'worker';
      } catch (_err) {
        if (worker) {
          worker.terminate();
          worker = null;
        }
      }
    }

    // Fallback: main-thread 2D canvas
    if (!worker) {
      var ctx = typeof canvas.getContext === 'function' ? canvas.getContext('2d') : null;
      if (!ctx) return function () {};
      renderer = createRenderer(canvas, ctx, {
        opts: opts,
        width: size.width,
        height: size.height,
        dpr: size.dpr,
        colors: colors,
        reducedMotion: reducedMotion,
        isConnected: function () { return canvas.isConnected; },
      });
      if (trackSplashMode) window.__SANDBOX_IT_SPLASH_MODE__ = 'main';
    }

    function onResize() {
      var s = getSize();
      size = s;
      if (worker) {
        worker.postMessage({ type: 'resize', width: s.width, height: s.height, dpr: s.dpr });
      } else if (renderer) {
        renderer.resize(s.width, s.height, s.dpr);
      }
    }

    function onPointerMove(e) {
      if (size.width <= 0 || size.height <= 0) return;
      var rect = canvas.getBoundingClientRect();
      var nx = (e.clientX - rect.left) / size.width;
      var ny = (e.clientY - rect.top) / size.height;
      if (worker) {
        worker.postMessage({ type: 'pointer', nx: nx, ny: ny, active: true });
      } else if (renderer) {
        renderer.setPointer(nx, ny, true);
      }
    }

    function onPointerLeave() {
      if (worker) {
        worker.postMessage({ type: 'pointer', active: false });
      } else if (renderer) {
        renderer.setPointer(0, 0, false);
      }
    }

    var observer = new MutationObserver(function () {
      var nextColors = readThemeColors();
      if (worker) {
        worker.postMessage({ type: 'theme', colors: nextColors });
      } else if (renderer) {
        renderer.setColors(nextColors);
      }
    });
    observer.observe(document.documentElement, { attributes: true, attributeFilter: ['class', 'style'] });

    window.addEventListener('resize', onResize, { passive: true });
    if (!reducedMotion) {
      window.addEventListener('pointermove', onPointerMove, { passive: true });
      window.addEventListener('pointerleave', onPointerLeave, { passive: true });
    }

    var stopped = false;
    return function stop() {
      if (stopped) return;
      stopped = true;
      observer.disconnect();
      window.removeEventListener('resize', onResize);
      window.removeEventListener('pointermove', onPointerMove);
      window.removeEventListener('pointerleave', onPointerLeave);
      if (worker) {
        worker.postMessage({ type: 'stop' });
        worker.terminate();
        worker = null;
      }
      if (renderer) {
        renderer.stop();
        renderer = null;
      }
    };
  }

  var api = {
    DEFAULTS: DEFAULTS,
    parseCssColor: parseCssColor,
    blendRgb: blendRgb,
    projectPoint: projectPoint,
    rayPlaneHit: rayPlaneHit,
    start: start,
  };

  if (typeof globalThis !== 'undefined') {
    globalThis.__SANDBOX_IT_WAVE_GRID__ = api;
  }

  if (typeof document !== 'undefined') {
    window.__SANDBOX_IT_SPLASH_START__ =
      typeof performance !== 'undefined' ? performance.now() : Date.now();
    var canvas = document.getElementById('app-splash-bg');
    if (canvas) {
      window.__SANDBOX_IT_STOP_SPLASH_BG__ = start(canvas, undefined, true);
    }
  }
})();
