// What may be said in the pond (docs/town/池塘.md), and nothing else. Pure: no sockets, no clock, so it can be tried anywhere.

export const V = 1
export const SEATS = 20, BOX = 20
export const WIDE = 1000, DEEP = 800, FAR = 60, SPEED = 220
/// How many words there are of each kind (docs/town/words.json); `wear` counts from 1, `species` 0 is one that nobody knows.
const SPECIES = 13, FIRST = 48, SECOND = 48, WEARS = 8

/// What comes in: for each kind, from where to where every number may be. The kind itself comes first and is not listed.
const IN = [
  [[0, 1e9]],                                                                                                      // 0 clock
  [[0, 999], [0, SPECIES], [0, FIRST - 1], [0, SECOND - 1], [0, WEARS], [0, 2], [0, 6], [0, 2 ** 31 - 1]],         // 1 hello
  [[0, WIDE], [0, DEEP]],                                                                                          // 2 walk
  [[0, 15]],                                                                                                       // 3 act
  [[0, 63]],                                                                                                       // 4 say
  [[0, BOX], [0, 1], [-FAR, FAR], [-FAR, FAR]],                                                                    // 5 pull
  [[0, BOX], [0, 1]],                                                                                              // 6 drop
  [],                                                                                                              // 7 corn
  [[0, 2 ** 31 - 1]],                                                                                              // 8 grab
  [[0, 1]],                                                                                                        // 9 rope
  [[0, 2 ** 31 - 1], [1, 60]],                                                                                     // 10 trip
]
export const CLOCK = 0, HELLO = 1, WALK = 2, ACT = 3, SAY = 4, PULL = 5, DROP = 6, CORN = 7, GRAB = 8, ROPE = 9, TRIP = 10, HERE = 11, GONE = 12

/// The numbers of a message, or null: with one thing wrong there is no message.
export const read = text => {
  if (typeof text !== 'string' || text.length > 80 || !/^\[\d{1,2}(,-?\d{1,10})*\]$/.test(text)) return null
  let m
  try { m = JSON.parse(text) } catch { return null }
  const ranges = IN[m[0]]
  if (!ranges || m.length !== ranges.length + 1) return null
  return ranges.every(([from, to], i) => m[i + 1] >= from && m[i + 1] <= to) ? m : null
}

/// Where somebody is by now who has set out from there to there at that time.
export const along = ([x0, y0, x1, y1, t], now) => {
  const long = Math.hypot(x1 - x0, y1 - y0) / SPEED * 1000, k = long ? Math.min(Math.max((now - t) / long, 0), 1) : 1
  return [Math.round(x0 + (x1 - x0) * k), Math.round(y0 + (y1 - y0) * k)]
}

/// Where the rope is turned (as `ROPE` in crates/core/src/town/tang/mod.rs), and where number i of n stands at it. Four and more: the first
/// two turn it.
export const TWO = 4
/// Sixty times round, faster and faster (`Rope::gap` in crates/core/src/town/tang/plays.rs): so long it all lasts, in milliseconds.
export const ROUNDS = 60, LASTS = Array.from({ length: ROUNDS }, (_, i) => Math.max(620, 1280 - 20 * i)).reduce((a, b) => a + b)
export const place = (i, n) => {
  if (n >= TWO && i < 2) return [i ? 890 : 110, 460]
  const many = n >= TWO ? n - 2 : n, k = n >= TWO ? i - 2 : i, apart = Math.min(120, 560 / Math.max(many, 1))
  return [Math.round(500 + (k - (many - 1) / 2) * apart), 460 + (k % 2) * (many > 5 ? 22 : 4)]
}
/// The same round a corn.
export const beside = (i, x, y) => [Math.min(Math.max(Math.round(x + Math.cos(2.4 * i) * 95), 40), WIDE - 40), Math.min(Math.max(Math.round(y + Math.sin(2.4 * i) * 45), 40), DEEP)]
/// Why the line was cut, for the page to say in its own way.
export const WHY = { odd: 4000, full: 4001, dry: 4002, idle: 4003, twin: 4004, old: 4005, fast: 4006 }
