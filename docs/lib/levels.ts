/** How much a reader should already know, from the first minute to every last control. */
export const levels = ['beginner', 'comfortable', 'expert'] as const;

export type Level = (typeof levels)[number];

export const levelNames: Record<Level, string> = {
  beginner: 'Beginner',
  comfortable: 'Comfortable',
  expert: 'Expert',
};

export const levelHints: Record<Level, string> = {
  beginner: 'For your first days. Nothing to know beforehand.',
  comfortable: 'For when you use Simulacra most days.',
  expert: 'For when you want every last control.',
};
