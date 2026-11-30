import type { ReactNode } from 'react';

/**
 * Lets its content drift into place as it scrolls into view. Browsers without scroll-driven
 * animations, and readers who asked for less motion, see it in place from the start.
 */
export function Reveal({ children, className = '' }: { children: ReactNode; className?: string }) {
  return <div className={`sim-reveal ${className}`}>{children}</div>;
}
