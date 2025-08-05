import { type ClassValue, clsx } from 'clsx'
import { twMerge } from 'tailwind-merge'

/**
 * A utility function that combines clsx and tailwind-merge for optimal className handling
 *
 * @param inputs - Class values to merge
 * @returns Merged className string
 *
 * @example
 * ```tsx
 * cn('px-2 py-1', 'px-3', { 'bg-red-500': isError }) // 'px-3 py-1 bg-red-500'
 * ```
 */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs))
}

export default cn
