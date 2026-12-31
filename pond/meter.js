// The water meter: one for all the ponds together (its name is `meter`). The whole thing lives on what costs nothing, and other things of the
// same account live on that too, so it shuts before that is used up. It knows a day and two sums, and nothing about any pond or anybody.
import { DurableObject } from 'cloudflare:workers'

/// Seconds awake and requests in a day (Greenwich). From SOFT on no new pond opens; from HARD on all of them close.
export const SOFT = { secs: 72000, asks: 40000 }, HARD = { secs: 80000, asks: 50000 }
/// So long at most it stays awake after somebody has said something, in milliseconds; and so many messages count as one request.
export const NAP = 10000, LETTERS = 20

export class Meter extends DurableObject {
  last = 0
  /// So much has been used since the last time. 0: there is water; 1: none for a new pond; 2: none.
  add(secs, asks) {
    const now = Date.now(), day = Math.floor(now / 864e5), kept = this.ctx.storage.kv.get('day')
    const sheet = kept?.day === day ? kept : { day, secs: 0, asks: 0 }
    // (What it takes itself counts as well.)
    sheet.secs += secs + Math.min(Math.max(now - this.last, 0), NAP) / 1000
    sheet.asks += asks + 1
    this.last = now
    const over = most => sheet.secs >= most.secs || sheet.asks >= most.asks
    // (Once it is shut for today there is nothing more to be written.)
    if (kept?.day !== day || !(kept.secs >= HARD.secs || kept.asks >= HARD.asks)) this.ctx.storage.kv.put('day', sheet)
    return over(HARD) ? 2 : over(SOFT) ? 1 : 0
  }
}
