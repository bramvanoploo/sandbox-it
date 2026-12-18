import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';
import type { FilesystemPathEntry } from './types/profile';

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function entryPath(entry: FilesystemPathEntry): string {
  return typeof entry === 'string' ? entry : entry.path;
}

export function parsePortList(input: string): number[] | null {
  const trimmed = input.trim();
  if (trimmed === '') return [];
  const ports: number[] = [];
  for (const part of trimmed.split(',')) {
    const value = Number(part.trim());
    if (!Number.isInteger(value) || value < 1 || value > 65535) return null;
    ports.push(value);
  }
  return ports;
}
