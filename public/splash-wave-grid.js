// Interactive, theme-aware Wave Grid canvas background for #app-splash and app tabs.
// Single self-hosted script used both on the main thread and as a dedicated
// Web Worker (via OffscreenCanvas). Uses WebGL point sprites by default with an
// automatic Canvas 2D fallback, pauses when hidden/blurred, and supports static mode.
// Satisfies Tauri's strict `default-src 'self'` CSP.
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
    maxFps: 20,
    maxDpr: 1,
    idleTimeoutMs: 10000,
    staticMode: false,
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
      maxFps:
        overrides && overrides.maxFps != null
          ? clamp(overrides.maxFps, 1, 120)
          : DEFAULTS.maxFps,
      maxDpr:
        overrides && overrides.maxDpr != null
          ? clamp(overrides.maxDpr, 1, 2)
          : DEFAULTS.maxDpr,
      idleTimeoutMs:
        overrides && overrides.idleTimeoutMs != null
          ? Math.max(0, overrides.idleTimeoutMs)
          : DEFAULTS.idleTimeoutMs,
      staticMode: Boolean(overrides && overrides.staticMode),
    };
  }

  function resolveBg(colors) {
    if (colors && colors.bg) return colors.bg;
    return colors && colors.isDark ? [11, 14, 18] : [244, 244, 245];
  }

  function nowMs() {
    return typeof performance !== 'undefined' ? performance.now() : Date.now();
  }

  function getReqFrame() {
    return typeof requestAnimationFrame === 'function'
      ? function (cb) {
          return requestAnimationFrame(cb);
        }
      : function (cb) {
          return setTimeout(function () {
            cb(nowMs());
          }, 16);
        };
  }

  function getCancelFrame() {
    return typeof cancelAnimationFrame === 'function'
      ? function (id) {
          cancelAnimationFrame(id);
        }
      : function (id) {
          clearTimeout(id);
        };
  }

  // GLSL ES 1.00 shaders (compatible with both WebGL2 and WebGL1).
  var VERTEX_SHADER_SRC = [
    'attribute vec2 a_grid;',
    'uniform float u_time;',
    'uniform float u_width;',
    'uniform float u_height;',
    'uniform float u_dpr;',
    'uniform float u_cosT;',
    'uniform float u_sinT;',
    'uniform float u_camY;',
    'uniform float u_camZ;',
    'uniform float u_focal;',
    'uniform float u_cosA;',
    'uniform float u_sinA;',
    'uniform float u_freq;',
    'uniform float u_fog;',
    'uniform float u_maxAlpha;',
    'uniform float u_crestMix;',
    'uniform float u_hoverMix;',
    'uniform float u_swellScale;',
    'uniform vec3 u_pointer;',
    'uniform vec3 u_fg;',
    'uniform vec3 u_primary;',
    'varying vec4 v_color;',
    'void main() {',
    '  float wx = a_grid.x;',
    '  float wz = a_grid.y;',
    '  float ax = wx * u_cosA - wz * u_sinA;',
    '  float az = wx * u_sinA + wz * u_cosA;',
    '  float wave =',
    '    sin(ax * 0.24 * u_freq + u_time * 1.15) * 0.95 +',
    '    cos(az * 0.22 * u_freq - u_time * 0.9) * 0.85 +',
    '    sin((ax + az) * 0.14 * u_freq + u_time * 0.65) * 0.45;',
    '  float swell = 0.0;',
    '  float hoverAmt = 0.0;',
    '  if (u_pointer.z > 0.01) {',
    '    float pdx = wx - u_pointer.x;',
    '    float pdz = wz - u_pointer.y;',
    '    float dist2 = pdx * pdx + pdz * pdz;',
    '    float falloff = exp(-dist2 / 28.0);',
    '    float dist = sqrt(dist2);',
    '    swell = falloff * u_pointer.z * u_swellScale * (2.4 + 0.55 * sin(dist * 1.1 - u_time * 4.5));',
    '    hoverAmt = clamp(falloff * u_pointer.z * 1.15, 0.0, 1.0);',
    '  }',
    '  float wy = wave + swell;',
    '  float ry = wy - u_camY;',
    '  float rz = wz - u_camZ;',
    '  float cy = ry * u_cosT + rz * u_sinT;',
    '  float cz = -ry * u_sinT + rz * u_cosT;',
    '  if (cz <= 0.5) {',
    '    gl_Position = vec4(2.0, 2.0, 0.0, 1.0);',
    '    gl_PointSize = 0.0;',
    '    v_color = vec4(0.0);',
    '    return;',
    '  }',
    '  float sx = u_width * 0.5 + (wx / cz) * u_focal;',
    '  float sy = u_height * 0.5 - (cy / cz) * u_focal;',
    '  if (sx < -8.0 || sx > u_width + 8.0 || sy < -8.0 || sy > u_height + 8.0) {',
    '    gl_Position = vec4(2.0, 2.0, 0.0, 1.0);',
    '    gl_PointSize = 0.0;',
    '    v_color = vec4(0.0);',
    '    return;',
    '  }',
    '  float normDepth = max(0.0, (cz - 4.0) / 36.0);',
    '  float fogFade = exp(-normDepth * normDepth * u_fog * 2.2);',
    '  float horizonFade = clamp((sy - u_height * 0.08) / (u_height * 0.28), 0.0, 1.0);',
    '  float alpha = fogFade * horizonFade * u_maxAlpha;',
    '  if (alpha < 0.012) {',
    '    gl_Position = vec4(2.0, 2.0, 0.0, 1.0);',
    '    gl_PointSize = 0.0;',
    '    v_color = vec4(0.0);',
    '    return;',
    '  }',
    '  float radius = clamp((u_focal * 0.062) / cz, 0.75, 3.4);',
    '  float crest = clamp((wave + 2.25) / 4.5, 0.0, 1.0) * u_crestMix;',
    '  float mixAmt = clamp(crest + hoverAmt * u_hoverMix, 0.0, 0.9);',
    '  vec3 rgb = mix(u_fg, u_primary, mixAmt);',
    '  float ndcX = (sx / u_width) * 2.0 - 1.0;',
    '  float ndcY = 1.0 - (sy / u_height) * 2.0;',
    '  gl_Position = vec4(ndcX, ndcY, 0.0, 1.0);',
    '  gl_PointSize = (radius * 2.0 + 1.0) * u_dpr;',
    '  v_color = vec4(rgb, alpha);',
    '}',
  ].join('\n');

  var FRAGMENT_SHADER_SRC = [
    'precision mediump float;',
    'varying vec4 v_color;',
    'void main() {',
    '  float dist = length(gl_PointCoord - vec2(0.5));',
    '  float mask = 1.0 - smoothstep(0.36, 0.5, dist);',
    '  float a = v_color.a * mask;',
    '  if (a < 0.004) discard;',
    '  gl_FragColor = vec4(v_color.rgb * a, a);',
    '}',
  ].join('\n');

  function compileShader(gl, type, source) {
    var shader = gl.createShader(type);
    if (!shader) return null;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
      gl.deleteShader(shader);
      return null;
    }
    return shader;
  }

  function webglContextOptions(preserveDrawingBuffer) {
    var opts = {
      alpha: false,
      antialias: false,
      depth: false,
      stencil: false,
      powerPreference: 'low-power',
    };
    if (preserveDrawingBuffer !== undefined) {
      opts.preserveDrawingBuffer = preserveDrawingBuffer;
    }
    return opts;
  }

  /** Shared frame loop, pause, pointer, and stop guards for WebGL and 2D renderers. */
  function createRendererController(init, backend) {
    var opts = resolveOpts(init.opts);
    var width = Math.max(1, init.width || 1);
    var height = Math.max(1, init.height || 1);
    var dpr = Math.min(init.dpr || 1, opts.maxDpr);
    var colors = init.colors;
    var isStatic = Boolean(init.reducedMotion || opts.staticMode);
    var isConnected = init.isConnected || function () { return true; };

    var pointerTarget = { x: 0, z: 0, strength: 0 };
    var pointer = { x: 0, z: 0, strength: 0 };
    var rafId = 0;
    var delayTimerId = 0;
    var frameIntervalMs = 1000 / opts.maxFps;
    var lastDrawMs = 0;
    var lastTimeSec = 0;
    var stopped = false;
    var paused = false;
    var startMs = nowMs();
    var pausedAt = 0;
    var totalPausedMs = 0;
    var reqFrame = getReqFrame();
    var cancelFrame = getCancelFrame();

    function cancelScheduledFrame() {
      if (delayTimerId) {
        clearTimeout(delayTimerId);
        delayTimerId = 0;
      }
      if (rafId) {
        cancelFrame(rafId);
        rafId = 0;
      }
    }

    function stop() {
      if (stopped) return;
      stopped = true;
      cancelScheduledFrame();
      if (backend.dispose) backend.dispose();
    }

    function drawFrame(timeSec) {
      if (stopped || !isConnected()) {
        stop();
        return;
      }
      lastTimeSec = timeSec;
      pointer.x += (pointerTarget.x - pointer.x) * 0.1;
      pointer.z += (pointerTarget.z - pointer.z) * 0.1;
      pointer.strength += (pointerTarget.strength - pointer.strength) * 0.08;
      backend.draw(timeSec, width, height, dpr, colors, pointer);
    }

    function scheduleNextFrame() {
      if (stopped || paused || rafId || delayTimerId) return;
      var remaining = frameIntervalMs - (nowMs() - lastDrawMs);
      if (remaining > 4) {
        delayTimerId = setTimeout(function () {
          delayTimerId = 0;
          if (!stopped && !paused) rafId = reqFrame(tick);
        }, remaining);
      } else {
        rafId = reqFrame(tick);
      }
    }

    function tick(now) {
      rafId = 0;
      if (stopped || paused) return;
      lastDrawMs = nowMs();
      drawFrame((now - startMs - totalPausedMs) * 0.001 * opts.speed);
      if (!stopped && !paused) scheduleNextFrame();
    }

    function setPaused(nextPaused) {
      var target = Boolean(nextPaused);
      if (stopped || isStatic || paused === target) return;
      paused = target;
      if (paused) {
        pausedAt = nowMs();
        cancelScheduledFrame();
      } else {
        totalPausedMs += Math.max(0, nowMs() - pausedAt);
        pausedAt = 0;
        scheduleNextFrame();
      }
    }

    backend.applySize(width, height, dpr);
    if (backend.applyColors) backend.applyColors(colors);
    lastDrawMs = nowMs();
    drawFrame(0);
    if (!isStatic) {
      scheduleNextFrame();
    }

    return {
      resize: function (w, h, nextDpr) {
        if (stopped) return;
        width = Math.max(1, w || 1);
        height = Math.max(1, h || 1);
        dpr = Math.min(nextDpr || 1, opts.maxDpr);
        backend.applySize(width, height, dpr);
        if (isStatic || paused) drawFrame(lastTimeSec);
      },
      setColors: function (nextColors) {
        if (stopped) return;
        colors = nextColors;
        if (backend.applyColors) backend.applyColors(colors);
        if (isStatic || paused) drawFrame(lastTimeSec);
      },
      setPointer: function (nx, ny, active) {
        if (stopped || isStatic) return;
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
      setPaused: setPaused,
      stop: stop,
    };
  }

  function createWebGLRenderer(canvas, gl, init) {
    var vertShader = compileShader(gl, gl.VERTEX_SHADER, VERTEX_SHADER_SRC);
    var fragShader = compileShader(gl, gl.FRAGMENT_SHADER, FRAGMENT_SHADER_SRC);
    if (!vertShader || !fragShader) {
      if (vertShader) gl.deleteShader(vertShader);
      if (fragShader) gl.deleteShader(fragShader);
      return null;
    }

    var program = gl.createProgram();
    if (!program) {
      gl.deleteShader(vertShader);
      gl.deleteShader(fragShader);
      return null;
    }
    gl.attachShader(program, vertShader);
    gl.attachShader(program, fragShader);
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      gl.deleteProgram(program);
      gl.deleteShader(vertShader);
      gl.deleteShader(fragShader);
      return null;
    }

    var opts = resolveOpts(init.opts);

    var halfCols = (opts.cols - 1) * 0.5;
    var halfRows = (opts.rows - 1) * 0.5;
    var vertexCount = opts.cols * opts.rows;
    var gridData = new Float32Array(vertexCount * 2);
    var ptr = 0;
    for (var r = opts.rows - 1; r >= 0; r--) {
      var wz = (r - halfRows) * opts.spacing;
      for (var c = 0; c < opts.cols; c++) {
        gridData[ptr++] = (c - halfCols) * opts.spacing;
        gridData[ptr++] = wz;
      }
    }

    var buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, gridData, gl.STATIC_DRAW);

    gl.useProgram(program);
    var aGrid = gl.getAttribLocation(program, 'a_grid');
    gl.enableVertexAttribArray(aGrid);
    gl.vertexAttribPointer(aGrid, 2, gl.FLOAT, false, 0, 0);

    var uTime = gl.getUniformLocation(program, 'u_time');
    var uWidth = gl.getUniformLocation(program, 'u_width');
    var uHeight = gl.getUniformLocation(program, 'u_height');
    var uDpr = gl.getUniformLocation(program, 'u_dpr');
    var uCosT = gl.getUniformLocation(program, 'u_cosT');
    var uSinT = gl.getUniformLocation(program, 'u_sinT');
    var uCamY = gl.getUniformLocation(program, 'u_camY');
    var uCamZ = gl.getUniformLocation(program, 'u_camZ');
    var uFocal = gl.getUniformLocation(program, 'u_focal');
    var uCosA = gl.getUniformLocation(program, 'u_cosA');
    var uSinA = gl.getUniformLocation(program, 'u_sinA');
    var uFreq = gl.getUniformLocation(program, 'u_freq');
    var uFog = gl.getUniformLocation(program, 'u_fog');
    var uMaxAlpha = gl.getUniformLocation(program, 'u_maxAlpha');
    var uCrestMix = gl.getUniformLocation(program, 'u_crestMix');
    var uHoverMix = gl.getUniformLocation(program, 'u_hoverMix');
    var uSwellScale = gl.getUniformLocation(program, 'u_swellScale');
    var uPointer = gl.getUniformLocation(program, 'u_pointer');
    var uFg = gl.getUniformLocation(program, 'u_fg');
    var uPrimary = gl.getUniformLocation(program, 'u_primary');

    var theta = (opts.tiltDeg * Math.PI) / 180;
    var cosT = Math.cos(theta);
    var sinT = Math.sin(theta);
    var camY = opts.camDist * sinT;
    var camZ = -opts.camDist * cosT;
    var angleRad = (opts.angleDeg * Math.PI) / 180;

    gl.uniform1f(uCosT, cosT);
    gl.uniform1f(uSinT, sinT);
    gl.uniform1f(uCamY, camY);
    gl.uniform1f(uCamZ, camZ);
    gl.uniform1f(uCosA, Math.cos(angleRad));
    gl.uniform1f(uSinA, Math.sin(angleRad));
    gl.uniform1f(uFreq, opts.frequency);
    gl.uniform1f(uFog, opts.fog);
    gl.uniform1f(uCrestMix, opts.crestMix);
    gl.uniform1f(uHoverMix, opts.hoverMix);
    gl.uniform1f(uSwellScale, opts.swellScale);

    gl.clearColor(0, 0, 0, 1);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

    return createRendererController(init, {
      applyColors: function (nextColors) {
        var bg = resolveBg(nextColors);
        gl.useProgram(program);
        gl.clearColor(bg[0] / 255, bg[1] / 255, bg[2] / 255, 1.0);
        gl.uniform3f(uFg, nextColors.fg[0] / 255, nextColors.fg[1] / 255, nextColors.fg[2] / 255);
        gl.uniform3f(
          uPrimary,
          nextColors.primary[0] / 255,
          nextColors.primary[1] / 255,
          nextColors.primary[2] / 255,
        );
        gl.uniform1f(uMaxAlpha, nextColors.isDark ? opts.maxAlphaDark : opts.maxAlphaLight);
      },
      applySize: function (w, h, nextDpr) {
        var pw = Math.round(w * nextDpr);
        var ph = Math.round(h * nextDpr);
        canvas.width = pw;
        canvas.height = ph;
        gl.viewport(0, 0, pw, ph);
        gl.useProgram(program);
        gl.uniform1f(uWidth, w);
        gl.uniform1f(uHeight, h);
        gl.uniform1f(uDpr, nextDpr);
        gl.uniform1f(uFocal, h * opts.focalScale);
      },
      draw: function (timeSec, _w, _h, _dpr, _colors, pointer) {
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.useProgram(program);
        gl.uniform1f(uTime, timeSec);
        gl.uniform3f(uPointer, pointer.x, pointer.z, pointer.strength);
        gl.drawArrays(gl.POINTS, 0, vertexCount);
      },
      dispose: function () {
        gl.deleteBuffer(buffer);
        gl.deleteProgram(program);
        gl.deleteShader(vertShader);
        gl.deleteShader(fragShader);
      },
    });
  }

  /** Canvas 2D fallback renderer when WebGL is unavailable. */
  function create2DRenderer(canvas, ctx, init) {
    var opts = resolveOpts(init.opts);

    var theta = (opts.tiltDeg * Math.PI) / 180;
    var cosT = Math.cos(theta);
    var sinT = Math.sin(theta);
    var camY = opts.camDist * sinT;
    var camZ = -opts.camDist * cosT;
    var angleRad = (opts.angleDeg * Math.PI) / 180;
    var cosA = Math.cos(angleRad);
    var sinA = Math.sin(angleRad);

    return createRendererController(init, {
      applySize: function (w, h, nextDpr) {
        canvas.width = Math.round(w * nextDpr);
        canvas.height = Math.round(h * nextDpr);
        ctx.setTransform(nextDpr, 0, 0, nextDpr, 0, 0);
      },
      draw: function (timeSec, width, height, _dpr, colors, pointer) {
        var bg = resolveBg(colors);
        ctx.fillStyle = 'rgb(' + bg[0] + ',' + bg[1] + ',' + bg[2] + ')';
        ctx.fillRect(0, 0, width, height);

        var halfCols = (opts.cols - 1) * 0.5;
        var halfRows = (opts.rows - 1) * 0.5;
        var maxAlpha = colors.isDark ? opts.maxAlphaDark : opts.maxAlphaLight;
        var minDepth = 4;
        var fogRange = 36;
        var freq = opts.frequency;
        var focal = height * opts.focalScale;
        var halfW = width * 0.5;
        var halfH = height * 0.5;
        var horizonStart = height * 0.08;
        var horizonSpan = height * 0.28;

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

            var ry = wave + swell - camY;
            var rz = wz - camZ;
            var cy = ry * cosT + rz * sinT;
            var cz = -ry * sinT + rz * cosT;
            if (cz <= 0.5) continue;

            var sx = halfW + (wx / cz) * focal;
            var sy = halfH - (cy / cz) * focal;
            if (sx < -8 || sx > width + 8 || sy < -8 || sy > height + 8) continue;

            var normDepth = Math.max(0, (cz - minDepth) / fogRange);
            var fogFade = Math.exp(-normDepth * normDepth * opts.fog * 2.2);
            var horizonFade = clamp((sy - horizonStart) / horizonSpan, 0, 1);
            var alpha = fogFade * horizonFade * maxAlpha;
            if (alpha < 0.012) continue;

            var radius = clamp((focal * 0.062) / cz, 0.75, 3.4);
            var crestMix = clamp((wave + 2.25) / 4.5, 0, 1) * opts.crestMix;
            var mix = clamp(crestMix + hoverMix * opts.hoverMix, 0, 0.9);
            var rgb = blendRgb(colors.fg, colors.primary, mix);

            ctx.fillStyle =
              'rgba(' + rgb[0] + ',' + rgb[1] + ',' + rgb[2] + ',' + alpha.toFixed(3) + ')';
            ctx.beginPath();
            ctx.arc(sx, sy, radius, 0, Math.PI * 2);
            ctx.fill();
          }
        }
      },
    });
  }

  function createBestRenderer(canvas, init) {
    if (typeof canvas.getContext !== 'function') return null;
    var isStatic = Boolean(init.reducedMotion || (init.opts && init.opts.staticMode));
    var glOpts = webglContextOptions(isStatic);
    var gl = null;
    try {
      gl = canvas.getContext('webgl2', glOpts) || canvas.getContext('webgl', glOpts);
    } catch (_err) {
      gl = null;
    }
    if (gl) {
      var glRenderer = createWebGLRenderer(canvas, gl, init);
      if (glRenderer) return glRenderer;
    }
    var ctx = null;
    try {
      ctx = canvas.getContext('2d', { alpha: false }) || canvas.getContext('2d');
    } catch (_err2) {
      ctx = null;
    }
    if (!ctx) return null;
    return create2DRenderer(canvas, ctx, init);
  }

  // Dedicated Web Worker entry point
  var isWorker =
    typeof WorkerGlobalScope !== 'undefined' && typeof self !== 'undefined' && self instanceof WorkerGlobalScope;

  if (isWorker) {
    var workerRenderer = null;
    self.onmessage = function (ev) {
      var msg = ev.data;
      if (!msg || !msg.type) return;
      if (msg.type === 'probe-webgl') {
        var probeOpts = webglContextOptions();
        var testGl = null;
        try {
          testGl =
            msg.canvas &&
            (msg.canvas.getContext('webgl2', probeOpts) || msg.canvas.getContext('webgl', probeOpts));
        } catch (_err) {
          testGl = null;
        }
        self.postMessage({ type: 'probe-result', webgl: Boolean(testGl) });
      } else if (msg.type === 'init' && msg.canvas) {
        workerRenderer = createBestRenderer(msg.canvas, {
          opts: msg.opts,
          width: msg.width,
          height: msg.height,
          dpr: msg.dpr,
          colors: msg.colors,
          reducedMotion: msg.reducedMotion,
        });
        if (workerRenderer) {
          self.postMessage({ type: 'ready' });
        }
      } else if (msg.type === 'resize' && workerRenderer) {
        workerRenderer.resize(msg.width, msg.height, msg.dpr);
      } else if (msg.type === 'theme' && workerRenderer) {
        workerRenderer.setColors(msg.colors);
      } else if (msg.type === 'pointer' && workerRenderer) {
        workerRenderer.setPointer(msg.nx, msg.ny, msg.active);
      } else if (msg.type === 'pause' && workerRenderer) {
        workerRenderer.setPaused(Boolean(msg.paused));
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
  var workerWebGLSupported = null;

  function readThemeColors() {
    var isDark = document.documentElement.classList.contains('dark');
    var style = window.getComputedStyle(document.documentElement);
    var bgFallback = isDark ? [11, 14, 18] : [244, 244, 245];
    var fgFallback = isDark ? [244, 244, 245] : [24, 24, 27];
    var primaryFallback = isDark ? [59, 130, 246] : [37, 99, 235];
    return {
      bg: parseCssColor(style.getPropertyValue('--background'), bgFallback),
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
    var isStatic = Boolean(reducedMotion || opts.staticMode);
    var onReady = overrides && typeof overrides.onReady === 'function' ? overrides.onReady : null;
    var readyFired = false;
    function fireReady() {
      if (readyFired || stopped) return;
      readyFired = true;
      if (onReady) onReady();
    }

    var cachedRect = canvas.getBoundingClientRect();
    function getSize() {
      cachedRect = canvas.getBoundingClientRect();
      return {
        width: Math.max(1, cachedRect.width || window.innerWidth || 1),
        height: Math.max(1, cachedRect.height || window.innerHeight || 1),
        dpr: Math.min(window.devicePixelRatio || 1, opts.maxDpr),
      };
    }

    var worker = null;
    var workerInited = false;
    var renderer = null;
    var stopped = false;
    var isBlurred = false;
    var isWindowHidden = false;
    var isIdle = false;
    var idleTimerId = 0;
    var lastActivityMs = 0;
    var size = getSize();
    var colors = readThemeColors();

    function shouldBePaused() {
      return Boolean(document.hidden || isBlurred || isWindowHidden || isIdle);
    }

    function applyPaused() {
      if (isStatic || stopped) return;
      var shouldPause = shouldBePaused();
      if (worker && workerInited) {
        worker.postMessage({ type: 'pause', paused: shouldPause });
      } else if (renderer) {
        renderer.setPaused(shouldPause);
      }
    }

    function initMainThread() {
      if (stopped || renderer) return;
      renderer = createBestRenderer(canvas, {
        opts: opts,
        width: size.width,
        height: size.height,
        dpr: size.dpr,
        colors: colors,
        reducedMotion: reducedMotion,
        isConnected: function () { return canvas.isConnected; },
      });
      if (!renderer) return;
      if (trackSplashMode) window.__SANDBOX_IT_SPLASH_MODE__ = 'main';
      if (!isStatic && shouldBePaused()) {
        renderer.setPaused(true);
      }
      fireReady();
    }

    function fallbackToMain(w, markUnsupported) {
      if (markUnsupported) workerWebGLSupported = false;
      if (w) {
        try {
          w.terminate();
        } catch (_err) {
          // Ignore terminate errors
        }
      }
      if (worker === w) worker = null;
      initMainThread();
    }

    function initWorkerWithCanvas(w) {
      if (stopped || workerInited) return;
      try {
        var offscreen = canvas.transferControlToOffscreen();
        w.onmessage = function (ev) {
          if (ev.data && ev.data.type === 'ready') {
            w.onmessage = null;
            fireReady();
          }
        };
        w.postMessage(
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
        workerInited = true;
        if (trackSplashMode) window.__SANDBOX_IT_SPLASH_MODE__ = 'worker';
        if (!isStatic && shouldBePaused()) {
          w.postMessage({ type: 'pause', paused: true });
        }
      } catch (_err) {
        fallbackToMain(w, true);
      }
    }

    // Prefer dedicated Worker + OffscreenCanvas only when WebGL works inside the worker;
    // otherwise try main-thread WebGL before falling back to 2D.
    if (
      typeof Worker === 'function' &&
      typeof canvas.transferControlToOffscreen === 'function' &&
      workerWebGLSupported !== false
    ) {
      if (workerWebGLSupported === true) {
        try {
          worker = new Worker('/splash-wave-grid.js');
          worker.onerror = function () {
            if (!workerInited && worker) {
              fallbackToMain(worker, true);
            }
          };
          initWorkerWithCanvas(worker);
        } catch (_err) {
          fallbackToMain(worker, false);
        }
      } else if (typeof OffscreenCanvas === 'function') {
        try {
          var probeWorker = new Worker('/splash-wave-grid.js');
          worker = probeWorker;
          probeWorker.onmessage = function (ev) {
            if (stopped) {
              try {
                probeWorker.terminate();
              } catch (_err) {
                // Ignore terminate errors
              }
              return;
            }
            if (!ev.data || ev.data.type !== 'probe-result') return;
            probeWorker.onmessage = null;
            if (ev.data.webgl) {
              workerWebGLSupported = true;
              initWorkerWithCanvas(probeWorker);
            } else {
              fallbackToMain(probeWorker, true);
            }
          };
          probeWorker.onerror = function () {
            if (!workerInited && worker === probeWorker) {
              fallbackToMain(probeWorker, true);
            }
          };
          var probe = new OffscreenCanvas(1, 1);
          probeWorker.postMessage({ type: 'probe-webgl', canvas: probe }, [probe]);
        } catch (_err) {
          fallbackToMain(worker, true);
        }
      } else {
        initMainThread();
      }
    } else {
      initMainThread();
    }

    var pointerRafId = 0;
    var pendingPointer = null;
    var reqFrame = getReqFrame();
    var cancelFrame = getCancelFrame();

    function armIdleTimer(force) {
      if (stopped || isStatic || opts.idleTimeoutMs <= 0) return;
      var now = nowMs();
      if (!force && !isIdle && idleTimerId && now - lastActivityMs < 500) return;
      lastActivityMs = now;
      if (idleTimerId) {
        clearTimeout(idleTimerId);
      }
      idleTimerId = setTimeout(function () {
        idleTimerId = 0;
        isIdle = true;
        applyPaused();
      }, opts.idleTimeoutMs);
      if (isIdle) {
        isIdle = false;
        applyPaused();
      }
    }

    function onUserActivity() {
      armIdleTimer(false);
    }

    function onVisibilityChange() {
      if (!document.hidden) armIdleTimer(true);
      applyPaused();
    }

    function onBlur() {
      isBlurred = true;
      applyPaused();
    }

    function onFocus() {
      isBlurred = false;
      armIdleTimer(true);
      applyPaused();
    }

    function onWindowVisibility(e) {
      isWindowHidden = Boolean(e && e.detail && e.detail.visible === false);
      if (!isWindowHidden) armIdleTimer(true);
      applyPaused();
    }

    function onResize() {
      var s = getSize();
      size = s;
      if (worker && workerInited) {
        worker.postMessage({ type: 'resize', width: s.width, height: s.height, dpr: s.dpr });
      } else if (renderer) {
        renderer.resize(s.width, s.height, s.dpr);
      }
    }

    function flushPointer() {
      pointerRafId = 0;
      if (!pendingPointer) return;
      var p = pendingPointer;
      pendingPointer = null;
      if (worker && workerInited) {
        worker.postMessage({ type: 'pointer', nx: p.nx, ny: p.ny, active: p.active });
      } else if (renderer) {
        renderer.setPointer(p.nx, p.ny, p.active);
      }
    }

    function onPointerMove(e) {
      onUserActivity();
      if (size.width <= 0 || size.height <= 0) return;
      if (!cachedRect || (cachedRect.width === 0 && cachedRect.height === 0)) {
        cachedRect = canvas.getBoundingClientRect();
      }
      pendingPointer = {
        nx: (e.clientX - cachedRect.left) / size.width,
        ny: (e.clientY - cachedRect.top) / size.height,
        active: true,
      };
      if (!pointerRafId) {
        pointerRafId = reqFrame(flushPointer);
      }
    }

    function onPointerLeave() {
      pendingPointer = { nx: 0, ny: 0, active: false };
      if (!pointerRafId) {
        pointerRafId = reqFrame(flushPointer);
      }
    }

    var observer = new MutationObserver(function () {
      var nextColors = readThemeColors();
      colors = nextColors;
      if (worker && workerInited) {
        worker.postMessage({ type: 'theme', colors: nextColors });
      } else if (renderer) {
        renderer.setColors(nextColors);
      }
    });
    observer.observe(document.documentElement, { attributes: true, attributeFilter: ['class', 'style'] });

    window.addEventListener('resize', onResize, { passive: true });
    if (!isStatic) {
      document.addEventListener('visibilitychange', onVisibilityChange);
      window.addEventListener('blur', onBlur);
      window.addEventListener('focus', onFocus);
      window.addEventListener('sandbox-it:window-visibility', onWindowVisibility);
      window.addEventListener('pointermove', onPointerMove, { passive: true });
      window.addEventListener('pointerleave', onPointerLeave, { passive: true });
      window.addEventListener('pointerdown', onUserActivity, { passive: true });
      window.addEventListener('keydown', onUserActivity, { passive: true });
      window.addEventListener('wheel', onUserActivity, { passive: true });
      window.addEventListener('scroll', onUserActivity, { passive: true, capture: true });
      armIdleTimer(true);
    }

    return function stop() {
      if (stopped) return;
      stopped = true;
      observer.disconnect();
      window.removeEventListener('resize', onResize);
      if (idleTimerId) {
        clearTimeout(idleTimerId);
        idleTimerId = 0;
      }
      if (!isStatic) {
        document.removeEventListener('visibilitychange', onVisibilityChange);
        window.removeEventListener('blur', onBlur);
        window.removeEventListener('focus', onFocus);
        window.removeEventListener('sandbox-it:window-visibility', onWindowVisibility);
        window.removeEventListener('pointermove', onPointerMove);
        window.removeEventListener('pointerleave', onPointerLeave);
        window.removeEventListener('pointerdown', onUserActivity);
        window.removeEventListener('keydown', onUserActivity);
        window.removeEventListener('wheel', onUserActivity);
        window.removeEventListener('scroll', onUserActivity, { capture: true });
      }
      if (pointerRafId) {
        try {
          cancelFrame(pointerRafId);
        } catch (_err) {
          // Ignore cancel errors during teardown
        }
        pointerRafId = 0;
      }
      pendingPointer = null;
      if (worker) {
        try {
          worker.postMessage({ type: 'stop' });
        } catch (_err2) {
          // Ignore post errors if worker already exited
        }
        try {
          worker.terminate();
        } catch (_err3) {
          // Ignore terminate errors
        }
        worker = null;
      }
      if (renderer) {
        try {
          renderer.stop();
        } catch (_err4) {
          // Ignore renderer teardown errors
        }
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
    window.__SANDBOX_IT_SPLASH_START__ = nowMs();
    var canvas = document.getElementById('app-splash-bg');
    if (canvas) {
      window.__SANDBOX_IT_STOP_SPLASH_BG__ = start(
        canvas,
        {
          onReady: function () {
            if (typeof requestAnimationFrame === 'function') {
              requestAnimationFrame(function () {
                canvas.classList.add('bg-ready');
              });
            } else {
              canvas.classList.add('bg-ready');
            }
          },
        },
        true,
      );
    }
  }
})();
