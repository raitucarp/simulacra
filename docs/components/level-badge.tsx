import { Flower2, Sprout, TreePine, type LucideIcon } from 'lucide-react';
import { levelHints, levelNames, type Level } from '@/lib/levels';

const icons: Record<Level, LucideIcon> = {
  beginner: Sprout,
  comfortable: Flower2,
  expert: TreePine,
};

/** Who a page is written for: Beginner, Comfortable or Expert. */
export function LevelBadge({ level }: { level: Level }) {
  const Icon = icons[level];
  return (
    <span className="sim-level not-prose" data-level={level} title={levelHints[level]}>
      <Icon aria-hidden className="size-3.5" />
      {levelNames[level]}
    </span>
  );
}
