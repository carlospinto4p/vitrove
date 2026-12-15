// Hiding the popup when the mouse leaves it. A click on the KDE panel moves
// no focus, so the popup cannot hide on losing the focus there, and under
// XWayland it cannot see clicks on Wayland windows such as the panel.

/** How long the mouse may be outside the popup before it hides, in ms. */
export const LEAVE_MS = 1000;

/** Call `hide` once the mouse has left `target` (the page) and stayed out
 *  for `delay` ms; coming back first cancels it. `mouseleave` only follows a
 *  `mouseenter`, so a popup the mouse never reached stays open. Returns a
 *  function that stops watching. */
export function hideOnLeave(target: EventTarget, hide: () => void, delay = LEAVE_MS): () => void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const cancel = () => {
    clearTimeout(timer);
    timer = undefined;
  };
  const leave = () => {
    cancel();
    timer = setTimeout(() => {
      timer = undefined;
      hide();
    }, delay);
  };
  target.addEventListener('mouseenter', cancel);
  target.addEventListener('mouseleave', leave);
  return () => {
    cancel();
    target.removeEventListener('mouseenter', cancel);
    target.removeEventListener('mouseleave', leave);
  };
}
