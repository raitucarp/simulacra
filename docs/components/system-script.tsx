/**
 * Notes the visitor's system on `<html data-os>` before the first paint, so the right download
 * button is there from the start and nothing moves. Without it (no JavaScript, or a system it does
 * not know) the Windows button shows, with the others beside it. `global.css` does the showing.
 */
const detect = `(function(){try{
var n=navigator,u=n.userAgent||'',d=n.userAgentData,p=(d&&d.platform)||n.platform||'',o='';
if(/iPhone|iPad|iPod|Android/i.test(u)||(d&&d.mobile)||(/Mac/i.test(p)&&n.maxTouchPoints>1))o='phone';
else if(/Win/i.test(p)||/Windows/i.test(u))o='windows';
else if(/Mac/i.test(p)||/Mac OS X/i.test(u))o='macos';
else if(/Linux|X11|CrOS|Chrome OS/i.test(p+' '+u))o='linux';
if(o)document.documentElement.setAttribute('data-os',o);
}catch(e){}})()`;

export function SystemScript() {
  return <script dangerouslySetInnerHTML={{ __html: detect }} />;
}
