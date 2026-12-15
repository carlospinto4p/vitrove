import { afterEach, beforeEach, describe, expect, it, vi, type Mock } from 'vitest';
import { hideOnLeave, LEAVE_MS } from './leave';

describe('hideOnLeave', () => {
  let page: EventTarget;
  let hide: Mock<() => void>;
  const send = (type: string) => page.dispatchEvent(new Event(type));

  beforeEach(() => {
    vi.useFakeTimers();
    page = new EventTarget();
    hide = vi.fn<() => void>();
  });
  afterEach(() => vi.useRealTimers());

  it('hides once the mouse has been out for the delay', () => {
    hideOnLeave(page, hide);
    send('mouseenter');
    send('mouseleave');
    vi.advanceTimersByTime(LEAVE_MS - 1);
    expect(hide).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(hide).toHaveBeenCalledOnce();
  });

  it('stays open when the mouse comes back in time', () => {
    hideOnLeave(page, hide);
    send('mouseleave');
    vi.advanceTimersByTime(LEAVE_MS / 2);
    send('mouseenter');
    vi.advanceTimersByTime(LEAVE_MS * 2);
    expect(hide).not.toHaveBeenCalled();
  });

  it('stays open when the mouse never reached it', () => {
    hideOnLeave(page, hide);
    vi.advanceTimersByTime(LEAVE_MS * 2);
    expect(hide).not.toHaveBeenCalled();
  });

  it('stops watching, and drops a pending hide, when stopped', () => {
    const stop = hideOnLeave(page, hide);
    send('mouseleave');
    stop();
    vi.advanceTimersByTime(LEAVE_MS * 2);
    send('mouseleave');
    vi.advanceTimersByTime(LEAVE_MS * 2);
    expect(hide).not.toHaveBeenCalled();
  });
});
