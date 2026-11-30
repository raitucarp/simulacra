'use client';

import { Check, Copy } from 'lucide-react';
import { useState } from 'react';

interface CopyButtonProps {
  /** What is copied. A path such as `/docs/getting-started/` is copied as a full address. */
  value: string;
  /** What the button says, and is called by screen readers when `hideLabel` is set. */
  label: string;
  hideLabel?: boolean;
  className?: string;
}

/** Copies a short text and says so for a moment. */
export function CopyButton({ value, label, hideLabel, className }: CopyButtonProps) {
  const [copied, setCopied] = useState(false);

  const copy = async () => {
    const text = value.startsWith('/') ? new URL(value, window.location.origin).href : value;
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      // Older browsers, and pages not served over https: select the text in a field and copy that.
      const field = document.createElement('textarea');
      field.value = text;
      field.style.position = 'fixed';
      field.style.opacity = '0';
      document.body.append(field);
      field.select();
      document.execCommand('copy');
      field.remove();
    }
    setCopied(true);
    window.setTimeout(() => setCopied(false), 2000);
  };

  const Icon = copied ? Check : Copy;
  return (
    <button type="button" onClick={copy} className={className} aria-label={hideLabel ? label : undefined} title={label}>
      <Icon aria-hidden className="size-4 shrink-0" />
      {hideLabel ? null : <span>{copied ? 'Copied' : label}</span>}
      <span role="status" className="sr-only">
        {copied ? 'Copied' : ''}
      </span>
    </button>
  );
}
