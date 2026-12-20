import type { ReminderDto } from './api';

export function localIso(d: Date): string {
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${y}-${m}-${day}`;
}

export function occursInMonth(
  r: ReminderDto,
  year: number,
  month: number,
  daysInMonth: number
): number | null {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(r.due_date)) return null;
  const ry = Number(r.due_date.slice(0, 4));
  const rm = Number(r.due_date.slice(5, 7)) - 1;
  const rd = Number(r.due_date.slice(8, 10));
  if (ry === year && rm === month) return rd <= daysInMonth ? rd : daysInMonth;
  if (!r.recurrence) return null;
  const diffMonths = (year - ry) * 12 + (month - rm);
  if (diffMonths <= 0) return null;
  const rec = r.recurrence.toLowerCase();
  if (rec === 'monthly') return Math.min(rd, daysInMonth);
  if (rec === 'quarterly' && diffMonths % 3 === 0) return Math.min(rd, daysInMonth);
  if (rec === 'yearly' && diffMonths % 12 === 0) return Math.min(rd, daysInMonth);
  return null;
}

export function formatShortMonthOnly(ym: string): string {
  const year = Number(ym.slice(0, 4));
  const monthIdx = Number(ym.slice(5, 7)) - 1;
  return new Date(year, monthIdx, 1).toLocaleDateString('en-IN', { month: 'short' });
}
