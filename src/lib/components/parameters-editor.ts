import type { CommandParameter } from '$lib/types/profile';

export function updateParameterRow(
  parameters: CommandParameter[],
  index: number,
  patch: Partial<CommandParameter>,
): CommandParameter[] {
  return parameters.map((row, idx) => (idx === index ? { ...row, ...patch } : row));
}

export function addParameterRow(parameters: CommandParameter[]): CommandParameter[] {
  return [...parameters, { flag: '', value: null }];
}

export function removeParameterRow(
  parameters: CommandParameter[],
  index: number,
): CommandParameter[] {
  return parameters.filter((_, idx) => idx !== index);
}
