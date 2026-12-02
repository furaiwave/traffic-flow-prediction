import { isAxiosError } from 'axios';
import { type ClassValue,clsx } from 'clsx';
import { twMerge } from 'tailwind-merge';

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

const compactNumber = new Intl.NumberFormat('uk-UA', { notation: 'compact', maximumFractionDigits: 1 });
const relativeTime = new Intl.RelativeTimeFormat('uk-UA', { numeric: 'auto' });

export function formatNumber(num: number): string {
  return compactNumber.format(num);
}

export function formatDate(date: string | Date): string {
  return new Date(date).toLocaleDateString('uk-UA', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
  });
}

export function formatDateTime(date: string | Date): string {
  return new Date(date).toLocaleString('uk-UA', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

export function formatRelativeTime(date: string | Date): string {
  const now = new Date();
  const then = new Date(date);
  const diffMs = now.getTime() - then.getTime();
  const diffMins = Math.floor(diffMs / 60000);
  const diffHours = Math.floor(diffMs / 3600000);
  const diffDays = Math.floor(diffMs / 86400000);

  if (diffMs < 0) return formatDate(date);
  if (diffMins < 1) return 'Щойно';
  if (diffMins < 60) return relativeTime.format(-diffMins, 'minute');
  if (diffHours < 24) return relativeTime.format(-diffHours, 'hour');
  if (diffDays < 7) return relativeTime.format(-diffDays, 'day');
  return formatDate(date);
}

export function getColorForSpeed(speed: number): string {
  if (speed >= 60) return 'hsl(var(--primary))';
  if (speed >= 40) return 'hsl(var(--warning))';
  return 'hsl(var(--destructive))';
}

export function getColorForOccupancy(occupancy: number): string {
  if (occupancy < 30) return 'hsl(var(--primary))';
  if (occupancy < 60) return 'hsl(var(--warning))';
  return 'hsl(var(--destructive))';
}

export function debounce<T extends (...args: any[]) => any>(
  fn: T,
  delay: number
): (...args: Parameters<T>) => void {
  let timeoutId: ReturnType<typeof setTimeout>;
  return (...args: Parameters<T>) => {
    clearTimeout(timeoutId);
    timeoutId = setTimeout(() => fn(...args), delay);
  };
}

export function generateId(): string {
  return Math.random().toString(36).substring(2, 15);
}
export function getApiErrorMessage(error: unknown, fallback: string): string {
  if (!isAxiosError(error)) return fallback;

  if (error.response?.data?.error?.code === 'INSUFFICIENT_DATA') {
    return 'Для прогнозу бракує вимірювань за останні 24 години. Завантажте щонайменше 10 спостережень для цієї станції.';
  }

  switch (error.response?.status) {
    case 403: return 'У вас немає дозволу на цю дію.';
    case 404: return 'Запитані дані не знайдено.';
    case 502: return 'Сервіс розрахунку прогнозів тимчасово недоступний.';
    case 429: return 'Забагато запитів. Спробуйте пізніше.';
    default: return fallback;
  }
}
