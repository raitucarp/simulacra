'use client';

import { ChevronRight } from 'lucide-react';
import { useEffect, useRef, type ComponentProps } from 'react';

/**
 * A table that scrolls sideways inside its own frame when it is wider than the page. The first
 * column stays in view, and a fade with an arrow on the right says there is more. The table itself
 * keeps its normal layout, so nothing changes where it fits.
 */
export function TableScroll(props: ComponentProps<'table'>) {
  const frame = useRef<HTMLDivElement>(null);
  const scroller = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const outer = frame.current;
    const inner = scroller.current;
    if (!outer || !inner) return;
    const update = () => {
      const room = inner.scrollWidth - inner.clientWidth;
      outer.toggleAttribute('data-overflow', room > 1);
      outer.toggleAttribute('data-more', room - inner.scrollLeft > 4);
      if (room > 1) inner.tabIndex = 0;
      else inner.removeAttribute('tabindex');
    };
    update();
    const observer = new ResizeObserver(update);
    observer.observe(inner);
    if (inner.firstElementChild) observer.observe(inner.firstElementChild);
    inner.addEventListener('scroll', update, { passive: true });
    return () => {
      observer.disconnect();
      inner.removeEventListener('scroll', update);
    };
  }, []);

  return (
    <div ref={frame} className="sim-table prose-no-margin my-6">
      <div ref={scroller} className="sim-table-scroller" role="region" aria-label="Table">
        <table {...props} />
      </div>
      <span aria-hidden className="sim-table-cue">
        <ChevronRight />
      </span>
    </div>
  );
}
