/** Structured data (schema.org JSON-LD) for search engines and AI tools; invisible on the page. */
export function JsonLd({ data }: { data: object }) {
  // `<` is escaped so text in the data can never close the script early.
  const json = JSON.stringify(data).replace(/</g, '\\u003c');
  return <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: json }} />;
}
