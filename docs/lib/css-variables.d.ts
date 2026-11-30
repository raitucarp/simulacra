import 'react';

declare module 'react' {
  interface CSSProperties {
    /** Place of an element in a row of entrances: each waits a little longer than the one before. */
    '--i'?: number;
  }
}
