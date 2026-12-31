// The line to the pond's server: opens it, keeps it, opens it again, and knows how late it is over there. What goes over it are lists of
// whole numbers (docs/town/池塘.md); what they mean is known to the program (gaga.wasm), not here.
//
//   const line = connect(room, { open: () => {}, hear: message => {}, cut: (why, again) => {} })
//   line.now()      milliseconds, as the server counts them        line.tell([2, 500, 400])        line.leave()

/// Codes with which the server cuts the line. After those there is no use in calling again.
export const WHY = { odd: 4000, full: 4001, dry: 4002, idle: 4003, twin: 4004, old: 4005, fast: 4006 }
const FINAL = new Set(Object.values(WHY))

export const LETTERS = '23456789abcdefghjkmnpqrstuvwxyz'
export const ROOM = /^[2-9a-hjkmnp-z]{8}$/
export const room = () => Array.from(crypto.getRandomValues(new Uint32Array(8)), n => LETTERS[n % 31]).join('')

/// So much may be said at a stretch, and so much in a millisecond. (The server lets 20 pass, and 8 in a second.)
const STRETCH = 17, PACE = 0.007
/// After so many milliseconds without an answer nobody is there any more.
const DEAF = 10000

export function connect(name, { open, hear, cut }) {
  const url = new URL(`pond/${name}`, location.href)
  url.protocol = url.protocol === 'https:' ? 'wss:' : 'ws:'
  let line = null, off = Date.now() - performance.now(), best = Infinity, tries = 0, timer = 0, beats = 0, deaf = 0, left = false
  const now = () => performance.now() + off
  // ---- to the server: never faster than it likes. What had to wait and has been said anew since is not said twice. ----
  let waits = [], spare = STRETCH, since = 0, later = 0
  const pump = () => {
    clearTimeout(later)
    const t = performance.now()
    spare = Math.min(STRETCH, spare + (t - since) * PACE)
    since = t
    while (waits.length && spare >= 1 && line?.readyState === 1) {
      spare--
      line.send(JSON.stringify(waits.shift()))
    }
    if (waits.length) later = setTimeout(pump, 150)
  }
  const tell = m => {
    if (line?.readyState !== 1) return
    // (A cheek is let go of as often as it is taken.)
    const old = waits.findIndex(q => q[0] === m[0] && m[0] !== 6 && (m[0] !== 5 || q[1] === m[1] && q[2] === m[2]))
    if (old >= 0) waits.splice(old, 1)
    waits.push(m)
    pump()
  }
  /// Asks how late it is. Of several answers that which was under way for the shortest time is the truest.
  const ask = () => tell([0, Math.round(performance.now())])
  const over = (mine, code) => {
    if (mine !== line || left) return
    clearInterval(beats)
    clearTimeout(deaf)
    line = null
    const again = !FINAL.has(code) && tries < 8
    if (again) timer = setTimeout(start, Math.min(500 * 1.8 ** tries++, 15000) * (0.7 + 0.6 * Math.random()))
    cut(code, again)
  }
  const listens = (mine, ms) => {
    clearTimeout(deaf)
    deaf = setTimeout(() => {
      mine.close()
      over(mine, 1006)
    }, ms)
  }
  /// (The server answers this in its sleep.)
  const beat = (mine, ms) => {
    if (mine.readyState !== 1) return
    mine.send('p')
    listens(mine, ms)
  }
  const start = () => {
    clearTimeout(timer)
    best = Infinity
    ;[waits, spare, timer] = [[], STRETCH, 0]
    const mine = line = new WebSocket(url)
    listens(mine, DEAF)
    mine.onopen = () => {
      if (mine !== line) return
      ask()
      open()
      setTimeout(ask, 400)
      setTimeout(ask, 1200)
      clearInterval(beats)
      beats = setInterval(() => beat(mine, DEAF), 45000)
    }
    mine.onmessage = ({ data }) => {
      if (mine !== line) return
      clearTimeout(deaf)
      if (data === 'o') return
      let all = null
      try { all = JSON.parse(data) } catch { /* that was nothing */ }
      if (!Array.isArray(all)) return
      for (const m of all) {
        // (Numbers, and no more of them than there is room for. What each of them may be is looked at once more by the program.)
        if (!Array.isArray(m) || !m.length || m.length > 64 || !m.every(Number.isFinite)) continue
        if (m[0] === 0) {
          const back = performance.now(), way = back - m[1]
          if (m.length === 3 && way >= 0 && way < best) [best, off] = [way, m[2] + way / 2 - back]
        } else {
          if (m[0] === 1) {
            tries = 0
            if (best === Infinity) off = m[3] - performance.now()
          }
          hear(m)
        }
      }
    }
    mine.onclose = ({ code }) => over(mine, code)
  }
  start()
  return {
    now,
    tell,
    get on() { return line?.readyState === 1 },
    /// People are back, or their net is: is the line still there? If one was to be opened later, then now.
    wakes() {
      if (left) return
      if (timer) {
        tries = 0
        start()
      } else if (line?.readyState === 1) {
        best = Infinity
        beat(line, 4000)
        ask()
      }
    },
    /// For good: somebody goes ashore.
    leave() {
      left = true
      for (const t of [timer, deaf, later]) clearTimeout(t)
      clearInterval(beats)
      line?.close(1000)
      line = null
    },
  }
}
