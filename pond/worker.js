// The pond of friends: https://nm-technology.com/gaga/pond/<number>, a WebSocket. What is said there: docs/town/池塘.md. One room for each
// number, twenty ducks at most; when the last one has gone nothing is left of it. Nothing is written down about anybody, here or in a log.
//
// A pond never touches its storage. What it has to know hangs on the lines of those who are there, so it outlives a nap (after ten silent
// seconds the memory is gone), costs no writing, and goes with them. Nobody sets an alarm either: whoever speaks has it look around.
import { along, beside, place, read, ACT, BOX, CLOCK, CORN, DROP, GONE, GRAB, HELLO, HERE, LASTS, PULL, ROPE, SAY, SEATS, TRIP, V, WALK, WHY } from './rules.js'
import { LETTERS, Meter, NAP } from './meter.js'
export { Meter }

const PATH = /^\/gaga\/pond\/([2-9a-hjkmnp-z]{8})$/
const HOME = 'https://nm-technology.com'
/// Not one of WHY: the line was dead, and whoever was at its other end may call again.
const DEAD = 1000

/// Lines into one pond, also those that have not said who they are; what one of them may say at a stretch, and in a second; how much rubbish
/// in a row.
const LINES = 24, STRETCH = 20, EACH = 8, ODD = 10
/// In milliseconds: to say hello; for a hand that does not move any more; without a word; without a sign of life (one is due every 45 seconds);
/// from one look around to the next; from one report to the meter to the next.
const GREETS = 10000, HAND = 3000, IDLE = 900000, SIGN = 150000, LOOK = 5000, REPORT = 300000
/// From the first one that wants it: so long others may come running for a corn, and so long until the next one may be put there.
const RUN = 1600, EATEN = 5200, LIES = 60000

const today = () => Math.floor(Date.now() / 864e5)
/// Says no: a page only gets to see the number when the line has been opened first. `all`: it is so everywhere, until tomorrow.
const shut = (why, all) => {
  const [theirs, ours] = Object.values(new WebSocketPair())
  ours.accept()
  ours.close(why, '')
  return new Response(null, { status: 101, webSocket: theirs, headers: all ? { 'X-Dry': '1' } : {} })
}
/// The day on which there was no water left for anybody: nobody has to be woken to say so again.
let dry = 0

export default {
  async fetch(request, env) {
    const room = PATH.exec(new URL(request.url).pathname)?.[1]
    if (!room) return new Response('嘎？', { status: 404 })
    if (request.headers.get('Upgrade')?.toLowerCase() !== 'websocket') return new Response('嘎？', { status: 426 })
    if (request.headers.get('Origin') !== HOME && env.OPEN !== '1') return new Response('嘎？', { status: 403 })
    if (dry === today()) return shut(WHY.dry)
    // (The pond is not told anything about who is calling, nor from where.)
    const answer = await env.POND.get(env.POND.idFromName(room)).fetch('https://pond/', { headers: { Upgrade: 'websocket' } })
    if (answer.headers.get('X-Dry')) dry = today()
    return answer
  },
}

/// Of a pond in which nobody has done anything: the corn, the rope, how many of them there have been; since when it was awake last, what it
/// has used since it told the meter, and when that was. `rev` counts up, for of several copies the last one holds.
const fresh = now => ({ rev: 0, corn: null, corns: 0, rope: null, turns: 0, last: now, secs: 0, asks: 0, told: now, missed: 0 })

/// One pond. On every line hangs { born, room } and, after its hello, { seat, look, way, pass, seen }; `way` is [x0, y0, x1, y1, t].
/// Nothing hangs on a line that is out.
export class Pond {
  constructor(ctx, env) {
    this.ctx = ctx
    this.env = env
    // (A line that only says it is still there does not wake anybody.)
    ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair('p', 'o'))
    this.room = this.lines().map(([, a]) => a.room).reduce((a, b) => a && a.rev >= b.rev ? a : b, null) ?? fresh(Date.now())
    // These may be forgotten in a nap: by then every bucket is full again and every hand has let go.
    this.buckets = new WeakMap()
    this.hands = new Map()
    this.looked = 0
  }
  async fetch() {
    this.wakes(Date.now())
    this.looks(null, Date.now())
    this.room.asks++
    if (!this.lines().length) {
      const level = await this.reports()
      if (level !== 0) return shut(WHY.dry, level === 2)
    }
    if (this.lines().length >= LINES) return shut(WHY.full)
    const [theirs, ours] = Object.values(new WebSocketPair())
    this.ctx.acceptWebSocket(ours)
    ours.serializeAttachment({ born: Date.now() })
    this.keeps(ours)
    return new Response(null, { status: 101, webSocket: theirs })
  }

  /// Every line that is not out, and what hangs on it.
  lines() {
    return this.ctx.getWebSockets().map(s => [s, s.deserializeAttachment()]).filter(([, a]) => a)
  }
  /// Of those, everybody who has said hello.
  all() {
    return this.lines().filter(([, a]) => a.seat !== undefined)
  }
  /// To all of them, in one letter.
  tell(...what) {
    const text = JSON.stringify(what)
    for (const [s] of this.all()) try { s.send(text) } catch { /* it has just gone */ }
  }
  /// Hangs what the pond knows on this line.
  keeps(line, more) {
    const a = line.deserializeAttachment()
    if (!a) return
    this.room.rev++
    line.serializeAttachment({ ...a, ...more, room: this.room })
  }

  // ---- what it costs ----

  /// It has been awake since the last time, but not for longer than it takes to nod off.
  wakes(now) {
    this.room.secs += Math.min(Math.max(now - this.room.last, 0), NAP) / 1000
    this.room.last = now
  }
  /// Tells the meter what has been used since, and hears whether there is water (Meter.add); null: it does not answer.
  async reports() {
    const room = this.room, { secs, asks } = room
    Object.assign(room, { secs: 0, asks: 0, told: Date.now() })
    try {
      const level = await this.env.METER.get(this.env.METER.idFromName('meter')).add(secs, asks)
      room.missed = 0
      return level
    } catch {
      room.secs += secs
      room.asks += asks
      room.missed++
      return null
    }
  }

  // ---- who has to go ----

  /// This line is out, whoever has ended it.
  out(line, now) {
    const { seat } = line.deserializeAttachment()
    line.serializeAttachment(null)
    if (seat !== undefined) {
      for (const [key, hand] of this.hands) {
        const [who, side] = key.split(',').map(Number)
        if (hand.by === seat) this.tell([DROP, who, seat, side, now])
        if (hand.by === seat || who === seat) this.hands.delete(key)
      }
      this.tell([GONE, seat])
      this.drops(seat, now)
    }
    const [next] = this.lines()
    if (next) return this.keeps(next[0])
    // That was the last one. (It stays awake for a moment.)
    this.room.secs += NAP / 1000
    this.ctx.waitUntil(this.reports())
    this.room = fresh(now)
    this.hands.clear()
  }
  cut(line, why, now) {
    this.out(line, now)
    try { line.close(why, '') } catch { /* it has just gone */ }
  }
  /// Who has not said hello, who has not said anything for long, whose line is dead. Not the one who is speaking.
  looks(speaks, now) {
    this.looked = now
    for (const [s, a] of this.lines()) {
      if (a.seat === undefined) {
        if (now - a.born > GREETS) this.cut(s, WHY.odd, now)
      } else if (s !== speaks) {
        const sign = Math.max(a.seen, this.ctx.getWebSocketAutoResponseTimestamp(s)?.getTime() ?? 0)
        if (now - a.seen > IDLE) this.cut(s, WHY.idle, now)
        else if (now - sign > SIGN) this.cut(s, DEAD, now)
      }
    }
  }

  // ---- what they say ----

  webSocketMessage(line, text) {
    const now = Date.now(), me = line.deserializeAttachment()
    // (It is out already, and has not heard of it yet.)
    if (!me) return
    this.wakes(now)
    this.room.asks += 1 / LETTERS
    const b = this.buckets.get(line) ?? { left: STRETCH, at: now, odd: 0 }
    b.left = Math.min(b.left + Math.max(now - b.at, 0) / 1000 * EACH, STRETCH) - 1
    b.at = now
    this.buckets.set(line, b)
    if (b.left < 0) return this.cut(line, WHY.fast, now)
    const m = read(text), here = me.seat !== undefined
    b.odd = m && (here || m[0] <= HELLO) ? 0 : b.odd + 1
    if (b.odd >= ODD) return this.cut(line, WHY.odd, now)
    if (!b.odd) {
      if (m[0] === CLOCK) line.send(JSON.stringify([[CLOCK, m[1], now]]))
      else if (here) this.does(m, me, line, now)
      else this.hello(line, m, now)
    }
    if (now - this.looked > LOOK) this.looks(line, now)
    if (now - this.room.told > REPORT) this.ctx.waitUntil(this.reports().then(level => {
      // (Better shut than too much: three times without an answer mean that there is no water.)
      if (level === 2 || this.room.missed > 2) for (const [s] of this.lines()) this.cut(s, WHY.dry, Date.now())
    }))
    this.keeps(line, here && !b.odd && m[0] !== CLOCK ? { seen: now } : {})
  }
  does(m, me, line, now) {
    const who = me.seat, { corn, rope } = this.room
    const goes = way => line.serializeAttachment(Object.assign(me, { way }))
    switch (m[0]) {
      case WALK: {
        this.drops(who, now)
        const way = [...along(me.way, now), m[1], m[2], now]
        goes(way)
        return this.tell([WALK, who, ...way])
      }
      case ACT: case SAY:
        return this.tell([m[0], who, m[1], now])
      case PULL: {
        // One hand for each cheek.
        const key = `${m[1]},${m[2]}`, hand = this.hands.get(key)
        if (hand && hand.by !== who && now - hand.t < HAND) return
        if (m[1] !== BOX && !this.all().some(([, a]) => a.seat === m[1])) return
        this.hands.set(key, { by: who, t: now })
        return this.tell([PULL, m[1], who, m[2], m[3], m[4], now])
      }
      case DROP: {
        const key = `${m[1]},${m[2]}`
        if (this.hands.get(key)?.by !== who) return
        this.hands.delete(key)
        return this.tell([DROP, m[1], who, m[2], now])
      }
      case CORN: {
        // One at a time.
        if (corn && !(corn.first ? now > corn.first + EATEN : now > corn.since + LIES)) return
        const [x, y] = along(me.way, now), at = [Math.min(Math.max(x + (x < 500 ? 120 : -120), 80), 920), Math.min(y + 20, 760)]
        const seed = crypto.getRandomValues(new Uint32Array(1))[0] >>> 1
        this.room.corn = { n: ++this.room.corns, by: who, at, seed, since: now, first: 0, who: [] }
        return this.tell([CORN, this.room.corn.n, who, ...at, seed, now])
      }
      case GRAB: {
        if (this.ropes(now).includes(who)) return
        if (!corn || corn.n !== m[1] || corn.who.includes(who) || corn.first && now > corn.first + RUN) return
        corn.first ||= now
        const way = [...along(me.way, now), ...beside(corn.who.push(who) - 1, ...corn.at), now]
        goes(way)
        return this.tell([GRAB, corn.n, who, now], [WALK, who, ...way])
      }
      case ROPE: {
        const on = this.ropes(now)
        if (!m[1]) return this.drops(who, now)
        if (on.includes(who) || on.length && now > rope.from) return
        return this.turns([...on, who], now)
      }
      case TRIP:
        if (rope?.n !== m[1] || !this.ropes(now).includes(who) || now < rope.from) return
        rope.over = true
        return this.tell([TRIP, rope.n, who, m[2], now])
    }
  }
  /// Who is at the rope: nobody, once somebody has tripped or it has had enough.
  ropes(now) {
    const { rope } = this.room
    return rope && !rope.over && now < rope.from + LASTS ? rope.who : []
  }
  /// Somebody goes away from it. While it turns, all of them fall.
  drops(who, now) {
    const { rope } = this.room, on = this.ropes(now)
    if (!on.includes(who)) return
    if (now < rope.from) return this.turns(on.filter(w => w !== who), now)
    rope.over = true
    this.tell([TRIP, rope.n, who, 0, now])
  }
  /// Who is at the rope, from now on: all of them go to their places, and it begins when they are there.
  turns(who, now) {
    const n = this.ropes(now).length ? this.room.rope.n : ++this.room.turns
    this.room.rope = { n, who, from: now + 5000 }
    const ways = this.all().filter(([, a]) => who.includes(a.seat)).map(([s, a]) => {
      a.way = [...along(a.way, now), ...place(who.indexOf(a.seat), who.length), now]
      s.serializeAttachment(a)
      return [WALK, a.seat, ...a.way]
    })
    this.tell([ROPE, n, now + 5000, ...who], ...ways)
  }

  hello(line, [, v, ...rest], now) {
    if (v !== V) return this.cut(line, WHY.old, now)
    const pass = rest.pop(), look = rest, others = this.all()
    // The same one once more: its old line is dead, only nobody has told us. It is where it was, and goes on to where it was going.
    const twin = others.find(([, a]) => a.pass === pass)
    const taken = new Set(others.map(([, a]) => a.seat)), seat = twin?.[1].seat ?? Array.from({ length: SEATS }, (_, i) => i).find(i => !taken.has(i))
    if (seat === undefined) return this.cut(line, WHY.full, now)
    const [x, y] = crypto.getRandomValues(new Uint32Array(2)).map(n => n % 200), at = [60 + x, 120 + y]
    const me = { born: now, seat, look, pass, way: twin?.[1].way ?? [...at, ...at, now], seen: now }
    const here = (a, fresh) => [HERE, a.seat, ...a.look, ...along(a.way, now), fresh]
    const goes = a => a.way[4] + 6000 > now ? [[WALK, a.seat, ...a.way]] : []
    if (twin) {
      twin[0].serializeAttachment(null)
      try { twin[0].close(WHY.twin, '') } catch { /* it was dead indeed */ }
    }
    // (It may have changed its hat.)
    if (!twin || `${twin[1].look}` !== `${look}`) this.tell(here(me, twin ? 0 : 1), ...goes(me))
    line.serializeAttachment(me)
    const all = this.all().map(([, a]) => a), { corn, rope } = this.room
    const there = corn && now < (corn.first ? corn.first + EATEN : corn.since + LIES)
    line.send(JSON.stringify([
      [HELLO, V, seat, now, this.seed()],
      ...all.map(a => here(a, 0)),
      ...all.flatMap(goes),
      ...there ? [[CORN, corn.n, corn.by, ...corn.at, corn.seed, corn.since], ...corn.who.map(w => [GRAB, corn.n, w, corn.first])] : [],
      ...this.ropes(now).length ? [[ROPE, rope.n, rope.from, ...rope.who]] : [],
    ]))
  }
  /// The same for everybody, as long as somebody is here: from it follows where the neighbour in its box goes.
  seed() {
    return parseInt(this.ctx.id.toString().slice(0, 7), 16)
  }

  webSocketClose(line) {
    if (!line.deserializeAttachment()) return
    this.wakes(Date.now())
    this.out(line, Date.now())
  }
  webSocketError(line) {
    this.webSocketClose(line)
  }
}
