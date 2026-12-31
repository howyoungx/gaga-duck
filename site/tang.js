// The pond of friends. Everything that happens in it is known to the program (gaga.wasm, crates/web/src/tang.rs); this page gives everybody a
// small canvas of their own, moves those sixty times a second, has as many of them drawn anew as there is time for, and carries numbers to
// and from the server (tang-line.js). What stands round them is in tang-scene.js.
import { speaker } from './gaga.js'
import { connect, room, LETTERS, WHY } from './tang-line.js'
import { board, byHand, count, learns, news, say, teaches, weed } from './tang-scene.js'

const $ = s => document.querySelector(s)
const root = document.documentElement, stage = $('#pond'), low = $('#low'), many = $('#many')
/// How many there can be (the ducks, the neighbour, the corn), and how many numbers there are about each (`Seen` in core/src/town/tang/).
const ALL = 22, SEATS = 20, CORN = 21, SEEN = 9
/// So many milliseconds of a frame are for drawing. Our own duck is drawn in any case.
const TIME = 7
/// Nobody has touched anything for so long, or has been elsewhere for so long: then it goes ashore by itself.
const IDLE = 10 * 60000, AWAY = 5 * 60000

// ---- which pond ----
/// (Whatever a chat has hung on to the end of a link does not count.)
const given = location.hash.slice(1).toLowerCase(), found = new RegExp(`^[${LETTERS}]{8}(?![a-z0-9])`).exec(given)
const name = found ? found[0] : room()
history.replaceState(null, '', `${location.pathname}#${name}`)
addEventListener('hashchange', () => location.reload())
const link = `${location.origin}${location.pathname}#${name}`
const another = () => { location.hash = room() }
const home = () => { location.href = './' }

// ---- the program ----
const code = await (async () => {
  const get = () => fetch(new URL('gaga.wasm', import.meta.url)).then(r => r.ok ? r : Promise.reject(r.status))
  return WebAssembly.compileStreaming(get()).catch(() => get().then(r => r.arrayBuffer()).then(b => WebAssembly.compile(b)))
})().catch(e => {
  board({ words: '它没孵出来。', small: '不是它的错，它说的。', does: [['再孵一次', () => location.reload()], ['回家', home]], read: true })
  throw e
})
const { exports: w } = await WebAssembly.instantiate(code, {})
const numbers = (Kind, at, n) => new Kind(w.memory.buffer, at >>> 0, n)
const letters = new TextDecoder()
const text = at => {
  if (!at) return ''
  const [from, length] = numbers(Uint32Array, at, 2)
  return letters.decode(new Uint8Array(w.memory.buffer, from, length))
}
const store = { get(k) { try { return localStorage.getItem(k) ?? '' } catch { return '' } }, set(k, v) { try { localStorage.setItem(k, v) } catch { /* it forgets */ } } }
const d = new Date()
w.clock(d.getTime() / 1000, d.getHours(), d.getMinutes(), d.getMonth() + 1, d.getDate(), d.getDay())
// (What the duck of the first page looks like. That is read here, never written.)
const bytes = new TextEncoder().encode(store.get('gaga')), at = w.letter(bytes.length)
new Uint8Array(w.memory.buffer, at, bytes.length).set(bytes)
w.tang_open(crypto.getRandomValues(new Uint32Array(1))[0])

// ---- sound ----
let quiet = store.get('gaga-pond-quiet') === '1'
const nest = new Worker(new URL('nest.js', import.meta.url))
const sound = speaker(() => quiet ? 0 : 0.8, order => nest.postMessage(order))
nest.onmessage = ({ data }) => sound.made(data)
nest.postMessage({ code })
for (const what of ['pointerdown', 'pointerup', 'keydown']) document.addEventListener(what, sound.unlock, { passive: true, capture: true })
const heard = at => {
  const [kind, speed, gain, pan, delay, special, ...shape] = numbers(Float32Array, at, 12)
  sound.play({ sound: kind, speed, gain, pan, delay, special, shape })
}

// ---- everybody has a canvas, a shadow, a name and a bubble ----
const make = (tag, name) => Object.assign(document.createElement(tag), { className: name })
const ones = Array.from({ length: ALL }, () => {
  const box = make('div', 'one'), shade = make('i', 'shade'), canvas = make('canvas', ''), tag = make('b', 'name'), bubble = make('p', 'says')
  box.append(shade, canvas, tag, bubble)
  box.hidden = bubble.hidden = true
  stage.append(box)
  return { box, shade, canvas, tag, bubble, ink: canvas.getContext('2d'), words: 0, there: false, wide: 0, off: 0, high: 0, long: 0, aside: 0, low: 0, lift: 0, at: '', x: 0, y: 0 }
})
const rope = $('#rope'), cord = rope.firstElementChild
const FRAME = [0, 1, 2].map(i => w.tang_frame(i))
let wide = 0, unit = 60, deep = 40, fine = Math.min(devicePixelRatio || 1, 2), view = [], lies = null, aside = 0, reach = 0
/// What goes on with the rope (`Tang::roped`), and the finger that is down.
let roped = [0, 0, 0, 0, 0], down = null
const HANDS = Math.min(2, Math.max(0, (navigator.hardwareConcurrency ?? 2) - 2))
/// Others that draw beside this page: each has the whole pond in a program of its own, hears the same and draws its share (tang-paint.js).
/// This page draws our own duck and whoever is in our hands: that must not wait for anybody.
const painters = Array.from({ length: HANDS }, (_, i) => {
  const p = { worker: new Worker(new URL('tang-paint.js', import.meta.url)), busy: false, last: 0 }
  p.worker.onmessage = ({ data }) => {
    p.busy = false
    const held = w.tang_held(), me = w.tang_me()
    for (const { k, wide, high, px } of data.all) if (k !== held && k !== me) lay(k, wide, high, new Uint8ClampedArray(px), data.view)
  }
  // (Without them this page does everything.)
  p.worker.onerror = () => {
    painters.splice(0).forEach(p => p.worker.terminate())
    w.tang_shares(0, 0)
  }
  p.worker.postMessage({ code, part: i + 1, of: HANDS })
  return p
})
w.tang_shares(0, painters.length)
const waters = document.querySelectorAll('.water'), reeds = $('.row')
/// The page looks so far to the side of the middle of the pond.
const shifts = () => {
  view[0] = (wide - 10 * unit) / 2 - aside
  w.tang_view(...view)
  for (const e of waters) e.style.translate = `${-aside}px`
  reeds.style.translate = `calc(-50% - ${aside}px) 0`
  lies = null
}
/// It keeps our own duck in sight, and when it is at the rope, all of that; under a finger the pond lies still.
const follows = secs => {
  if (!reach || down || !here) return
  const from = mine[0] - wide / 2, slack = 0.14 * wide
  const goal = roped[3] ? 0 : aside + from - Math.min(Math.max(from, -slack), slack)
  const by = (Math.min(Math.max(goal, -reach), reach) - aside) * (1 - Math.exp(-4 * secs))
  if (Math.abs(by) < 0.05) return
  aside += by
  shifts()
}
const measure = () => {
  const bar = low.offsetHeight, high = stage.clientHeight - bar
  wide = stage.clientWidth
  // (On a telephone held upright the pond is wider than the page, or nobody could get hold of a cheek: `follows`.)
  unit = Math.min(Math.max(wide / 10.8, Math.min(wide / 7.5, 60)), high / 5.6, 110)
  reach = Math.max(0, (10.8 * unit - wide) / 2)
  deep = Math.min((high - 2.9 * unit) / 8, unit * 1.7)
  const shore = 2.6 * unit + (high - 2.9 * unit - 8 * deep) / 2
  aside = Math.min(Math.max(aside, -reach), reach)
  view = [(wide - 10 * unit) / 2 - aside, shore, unit, deep, fine]
  for (const [k, v] of [['--u', unit], ['--shore', shore], ['--low', bar]]) root.style.setProperty(k, `${v}px`)
  painters.forEach(p => p.worker.postMessage({ view }))
  shifts()
}
const sizes = new ResizeObserver(measure)
sizes.observe(stage)
sizes.observe(low)
measure()

const floats = () => {
  const [left, top, u, deep] = view, y = top + 4.6 * deep
  rope.style.zIndex = 5
  cord.setAttribute('d', `M${left + 1.5 * u} ${y}q${0.6 * u} ${-0.16 * u} ${1.2 * u} 0t${1.1 * u} 0 ${1.2 * u} 0 ${1.2 * u} 0 ${1.1 * u} 0 ${1.2 * u} 0`)
}
/// How many ducks there are, where our own is, and when we came in.
let here = 0, mine = [0, 0], since = 0
/// Names that would lie on each other go below each other; what they say, above. (`o.x`, `o.y`: where its feet are.)
const spreads = () => {
  const all = ones.filter((o, k) => o.there && k !== CORN), few = here <= (wide < 700 ? 4 : 8)
  const near = (at, long, a, b) => Math.abs(at(a) - at(b)) < long(a) + long(b)
  const names = few ? all.sort((a, b) => a.y - b.y) : []
  names.forEach((o, i) => {
    let low = 0
    for (const q of names.slice(0, i)) if (near(o => o.x + o.aside, o => o.long, o, q) && Math.abs(o.y + low - q.y - q.low) < 15) low = Math.ceil(q.y + q.low + 15 - o.y)
    if (o.low !== low) o.tag.style.marginTop = `${o.low = low}px`
  })
  const talk = all.filter(o => o.words).sort((a, b) => b.y - a.y)
  talk.forEach((o, i) => {
    let { high } = o
    for (const q of talk.slice(0, i)) if (near(o => o.x + o.off + o.wide / 2, o => o.wide / 2 + 3, o, q) && Math.abs(o.y - high - q.y + q.lift) < 38) high = Math.round(o.y - q.y + q.lift + 38)
    high = Math.min(high, Math.round(o.y - 36))
    o.lift = high
    const at = `translate(${o.off}px,${-high}px) translateY(-100%)`
    if (o.at !== at) o.bubble.style.transform = o.at = at
  })
}
const show = () => {
  const all = numbers(Float32Array, w.tang_seen(), ALL * SEEN).slice(), me = w.tang_me()
  let n = 0
  ones.forEach((o, k) => {
    const [there, x, y, up, size, words, , , near] = all.subarray(k * SEEN)
    if (there && k < SEATS) n++
    if (o.there !== !!there) {
      o.there = !!there
      o.box.hidden = !there
      if (there && k !== CORN) o.tag.textContent = text(w.tang_name(k))
      o.long = o.tag.textContent.length * 6 + 6
      o.box.classList.toggle('mine', k === me)
      o.box.classList.toggle('new', !!there)
      if (k < SEATS && k !== me && performance.now() - since > 1000) news(there ? `来了一只：${o.tag.textContent}` : `走了一只：${o.tag.textContent}`)
    }
    if (!there) return
    if (k === me) mine = [x, y]
    ;[o.x, o.y] = [x, y]
    o.box.style.transform = `translate3d(${x}px,${y}px,0)`
    o.box.style.zIndex = Math.round(near * 100) + 10
    o.canvas.style.translate = `0 ${-up}px`
    o.shade.style.scale = `${size / (1 + up / unit)} 1`
    if (o.words !== words) {
      o.words = words
      const said = words ? text(w.tang_words(k)) : ''
      o.bubble.textContent = said
      o.bubble.hidden = !said
      // (A letter is as wide as it is high: nothing has to be measured.)
      o.wide = said.length * 15 + 28
    }
    const aside = Math.round(Math.max(o.long - x, 0) + Math.min(wide - o.long - x, 0))
    if (aside !== o.aside) o.tag.style.marginLeft = `${o.aside = aside}px`
    if (words) {
      // It stays on the page, sideways and at the top.
      o.off = Math.round(Math.min(Math.max(-o.wide / 2, 8 - x), wide - 8 - o.wide - x))
      o.high = Math.round(Math.min(2.1 * size * unit + up, y - 36))
    }
  })
  if (n !== here) {
    here = n
    many.textContent = n ? `塘里 ${n} 只` : ''
    stage.classList.toggle('crowd', n > (wide < 700 ? 4 : 8))
    speaks()
  }
  spreads()
  const at = w.tang_line()
  if (!at !== lies) {
    // Nobody is at it: it floats there, and a press on it is as good as the button (`ROPE` in core/src/town/tang/).
    lies = !at
    rope.classList.toggle('lies', lies)
    if (lies) floats()
  }
  if (at) {
    const [front, , ...p] = numbers(Float32Array, at, 52)
    cord.setAttribute('d', `M${p.map(v => v.toFixed(1)).join(' ')}`)
    rope.style.zIndex = front ? 471 : 455
  }
}
/// A picture that has been drawn goes onto its canvas.
const paint = at => {
  const [k, wide, high, from] = numbers(Int32Array, at, 4)
  lay(k, wide, high, new Uint8ClampedArray(w.memory.buffer, from >>> 0, wide * high * 4), view)
}
const lay = (k, wide, high, px, [, , unit, , fine]) => {
  const { canvas, ink } = ones[k]
  if (canvas.width !== wide || canvas.height !== high || canvas.fine !== fine) {
    [canvas.width, canvas.height, canvas.fine] = [wide, high, fine]
    Object.assign(canvas.style, { width: `${wide / fine}px`, height: `${high / fine}px`, left: `${-wide / fine / 2}px`, top: `${-Math.floor(FRAME[1] * unit * fine) / fine}px` })
  }
  ink.putImageData(new ImageData(px, wide, high), 0, 0)
}

// ---- in and out ----
/// Made up for this visit: whoever comes back with the same one, because the line was cut, gets their old place.
const pass = crypto.getRandomValues(new Uint32Array(1))[0]
/// `state`: 'comes' (not in yet), 'in', 'cut', 'ashore'.
let state = 'comes', line = null, hand = performance.now(), copied = 0
const alone = { words: '没人。正好。', small: '我可没想喊谁。', does: [['叫朋友来', () => calls()]] }
/// The board says what there is to be said now.
const speaks = () => {
  if (state !== 'in') return
  const lone = here === 1 && !roped[0]
  if (lone) {
    // (It comes up beside our duck, and not in front of it.)
    const [x, y] = mine, [, top] = view, broad = wide >= 700, high = 8 * deep
    root.style.setProperty('--sign-x', broad && Math.abs(x - wide / 2) < 2.6 * unit ? `${(x > wide / 2 ? -3 : 3) * unit}px` : '0px')
    root.style.setProperty('--sign-y', broad || !here ? .45 : y - top < 0.62 * high ? .74 : .2)
  }
  board(lone ? alone : null)
}
const joins = () => {
  root.classList.remove('ashore')
  state = 'comes'
  hand = performance.now()
  board(null)
  line = connect(name, {
    open: () => { w.tang_greets(pass); tells() },
    hear: m => {
      if (m[0] === 1) {
        [state, since, here] = ['in', performance.now(), 0]
        weed(false)
      }
      numbers(Float64Array, w.tang_room(m.length), m.length).set(m)
      w.tang_hears()
      painters.forEach(p => p.worker.postMessage({ hear: m }))
    },
    cut: (why, again) => {
      if (!again) return ashore(why)
      state = 'cut'
      board(null)
      weed(true)
      news('水草缠住了，等一下。')
    },
  })
}
const back = ['再下水', joins], fresh = ['开片新的', another], leaves = ['回家', home]
const ENDS = {
  [WHY.full]: ['塘满了。二十只，一只不多。', '挤不进来，不是不让你来。', fresh, ['再挤一下', joins]],
  [WHY.dry]: ['今天水满了。明天再来。', '不是赶你，是水说的。', leaves],
  [WHY.idle]: ['你发呆太久，它先上岸了。', '', back, leaves],
  [WHY.twin]: ['它在别处下水了。', '一只，不能站两个地方。', back, leaves],
  [WHY.old]: ['这页太旧了，水都凉了。', '', ['刷新', () => location.reload()], leaves],
  [WHY.odd]: ['颠三倒四，被请上岸了。', '刷新一下，好好说话。', ['刷新', () => location.reload()], leaves],
  [WHY.fast]: ['太闹了，请你上岸。', '歇口气再来。', back, leaves],
  out: ['上岸了。脚还湿着。', '它说它本来就要走。', back, leaves],
  lost: ['水草太密，没连上。', '看看网，再试一次。', ['再试一次', joins], leaves],
}
/// For good, until people press the button.
const ashore = why => {
  const [words, small, ...does] = ENDS[why] ?? ENDS.lost
  line.leave()
  state = 'ashore'
  root.classList.add('ashore')
  weed(false)
  teaches(false)
  count('', false, false)
  root.style.setProperty('--sign-x', '0px')
  root.style.setProperty('--sign-y', .45)
  board({ words, small, does, read: true })
}
const tells = () => {
  for (let at; (at = w.tang_tells());) {
    const [n, ...m] = numbers(Int32Array, at, 11)
    line.tell(m.slice(0, n))
  }
}
setInterval(() => { if (state !== 'ashore' && !document.hidden && performance.now() - hand > IDLE) ashore(WHY.idle) }, 5000)
let gone = 0, away = 0
document.addEventListener('visibilitychange', () => {
  if (state === 'ashore') return
  clearTimeout(away)
  if (document.hidden) {
    // Its hands are off everything: nobody is to wait for somebody who is not looking.
    gone = Date.now()
    sound.rest()
    w.tang_pointer(3, 0, 0)
    if (roped[3]) w.tang_does(9, 0)
    tells()
    away = setTimeout(() => ashore(WHY.idle), AWAY)
  } else if (Date.now() - gone > AWAY) ashore(WHY.idle)
  else {
    [hush, hand] = [true, performance.now()]
    line.wakes()
  }
})
addEventListener('online', () => line.wakes())
addEventListener('pagehide', () => line.leave())
addEventListener('pageshow', e => { if (e.persisted) location.reload() })

// ---- time ----
let last = performance.now(), hush = false
/// Too slow for two seconds (and it is our doing): the pictures get coarser, once and for all.
let frames = 0, busy = 0, from = last + 3000
const slower = (t, took) => {
  if (hush || t < from) return void (frames = busy = 0)
  frames++
  busy += took
  if (t - from < 2000) return
  if (frames < 100 && busy / frames > 4 && fine > 1) {
    fine = fine > 1.5 ? 1.5 : 1
    measure()
  }
  [frames, busy, from] = [0, 0, t]
}
const step = t => {
  requestAnimationFrame(step)
  if (state === 'ashore') return
  const began = performance.now(), now = line.now(), secs = Math.min((t - last) / 1000, 0.1)
  if (t - last > 1000) from = t + 1000
  // (What was to be heard while nobody was here is over.)
  for (let n = w.tang_tick(now, secs), i = 0; i < n && !hush; i++) heard(w.tang_cue(i))
  hush = false
  last = t
  tells()
  show()
  follows(secs)
  for (const p of painters) {
    if (p.busy) continue
    p.busy = true
    p.worker.postMessage({ now, secs: Math.min((t - p.last) / 1000, 0.1) })
    p.last = t
  }
  for (let at, n = 0; (n++ < 1 || performance.now() - began < TIME) && (at = w.tang_draw());) paint(at)
  ropes()
  slower(t, performance.now() - began)
}
let label = ''
const ropes = () => {
  const old = roped[0]
  roped = [...numbers(Float32Array, w.tang_roped(), 5)]
  const [stage, k, wait, role, n] = roped
  // (The first times it says when: so long before it comes, that people who press then are just in time.)
  count(!stage || !n ? '' : stage === 1 ? (wait > 3 ? '' : `${Math.ceil(wait)}`) : stage === 2 && role === 2 && k < 3 && wait < 0.45 ? '跳！' : stage === 2 && !k ? '来了' : `${k}`, stage === 3, !!role)
  teaches(state === 'in' && stage !== 3, role === 2 && stage < 3 ? 'leap' : stage === 1 && !role ? 'come' : '')
  const now = stage && stage < 3 ? (role ? '不摇了' : stage === 1 ? '快来跳' : '摇长绳') : '摇长绳'
  if (now !== label) {
    ropeButton.lastElementChild.textContent = label = now
    ropeButton.classList.toggle('calls', now === '快来跳')
  }
  if (!old !== !stage) speaks()
}
const ropeButton = $('[data-do="9"]')

// ---- fingers ----
const point = (kind, e) => numbers(Int32Array, w.tang_pointer(kind, e.clientX, e.clientY), 2)
let looks = null
/// Whose name is to be read.
const look = o => {
  if (o === looks) return
  looks?.box.classList.remove('look')
  looks = o
  o?.box.classList.add('look')
}
stage.addEventListener('pointerdown', e => {
  if (e.button || !e.isPrimary || state === 'ashore') return
  e.preventDefault()
  stage.setPointerCapture(e.pointerId)
  hand = performance.now()
  const leaps = roped[0] && roped[0] < 3 && roped[3] === 2 && (roped[0] === 2 || roped[2] < 3)
  const [what, who] = point(1, e)
  down = { what, x: e.clientX, y: e.clientY, leaps }
  if (leaps) learns('leap')
  look(what === 1 ? ones[who] : null)
  stage.classList.toggle('holds', w.tang_held() >= 0)
  tells()
  sound.near()
})
stage.addEventListener('pointermove', e => {
  if (!e.isPrimary || state === 'ashore') return
  const [what, who] = point(0, e)
  if (down) {
    if (w.tang_held() >= 0 && Math.hypot(e.clientX - down.x, e.clientY - down.y) > 0.15 * unit) learns('pull')
    return
  }
  stage.dataset.under = what
  look(what === 1 ? ones[who] : null)
})
const lifts = kind => e => {
  if (!e.isPrimary || !down) return
  point(kind, e)
  if (kind === 2 && !down.what && !down.leaps && Math.hypot(e.clientX - down.x, e.clientY - down.y) < 14) learns('walk')
  down = null
  stage.classList.remove('holds')
  if (e.pointerType !== 'mouse') look(null)
  tells()
}
stage.addEventListener('pointerup', lifts(2))
stage.addEventListener('pointercancel', lifts(3))
stage.addEventListener('contextmenu', e => e.preventDefault())

// ---- keys: the arrows walk, a piece at a time, where nobody stands ----
const WAYS = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }
let walked = 0
addEventListener('keydown', e => {
  if (state === 'ashore' || e.ctrlKey || e.metaKey || e.altKey) return
  hand = performance.now()
  // (Also when the button of the rope was the last thing they pressed: that would send it away from there.)
  if (e.key === ' ' && !e.target.closest('input') && w.tang_leaps()) {
    e.preventDefault()
    document.activeElement?.blur()
    learns('leap')
  }
  const way = !e.target.closest('input') && WAYS[e.key]
  if (!way || down) return
  e.preventDefault()
  if (hand - walked < 240 || roped[3] === 2 && roped[0] < 3) return
  for (const far of [1.6, 2.2, 1.1, 3]) {
    const [left, top] = view, x = Math.min(Math.max(mine[0] + way[0] * far * unit, left + 0.5 * unit), left + 9.5 * unit), y = Math.min(Math.max(mine[1] + way[1] * far * unit, top + 0.6 * deep), top + 8 * deep)
    const at = { clientX: x, clientY: y }
    if (point(0, at)[0]) continue
    point(1, at)
    point(2, at)
    learns('walk')
    walked = hand
    return tells()
  }
})

// ---- buttons ----
const copy = async () => {
  try { return await navigator.clipboard.writeText(link), true } catch { /* the old way, then */ }
  const field = Object.assign(document.createElement('textarea'), { value: link, readOnly: true })
  document.body.append(field)
  field.select()
  const done = document.execCommand('copy')
  field.remove()
  return done
}
/// The link is copied; and on a telephone its own list of people comes up beside.
const calls = async () => {
  hand = performance.now()
  const done = copy()
  if (navigator.share && matchMedia('(pointer: coarse)').matches) navigator.share({ text: '我在池塘里，不是在等你。', url: link }).catch(() => {})
  if (!await done) {
    if (state !== 'in') return say('链接在地址栏里，自己抄。')
    board({ words: '链接在这儿，自己抄。' })
    return byHand(link)
  }
  say('抄好了，贴给朋友。')
  for (const b of [$('[data-do="link"] span'), $('#sign button')]) if (b && state === 'in') b.textContent = '抄好了'
  clearTimeout(copied)
  copied = setTimeout(() => {
    $('[data-do="link"] span').textContent = '叫朋友来'
    if (state === 'in' && here === 1 && $('#sign button')) $('#sign button').textContent = '叫朋友来'
  }, 3200)
}
let pressed = 0, dice = -1
/// Another one than the last time.
const any = n => dice = (Math.max(dice, 0) + 1 + Math.floor(Math.random() * (n - 1))) % n
const does = {
  link: calls,
  out: () => ashore('out'),
  quiet: b => {
    quiet = !quiet
    store.set('gaga-pond-quiet', quiet ? '1' : '')
    b.setAttribute('aria-pressed', quiet)
    sound.level()
  },
  3: () => w.tang_does(3, any(8)),
  4: () => w.tang_does(4, any(64)),
  7: () => ones[CORN].there ? say('有一根了，先抢完。') : w.tang_does(7, 0),
  9: () => {
    const [stage, , , role] = roped
    if (stage > 1 && !role) return say(stage === 2 ? '等它们摔完再来。' : '让它们先爬起来。')
    learns('come')
    w.tang_does(9, role ? 0 : 1)
  },
}
document.addEventListener('click', e => {
  const b = e.target.closest('[data-do]'), t = performance.now()
  if (!b || t - pressed < 250) return
  pressed = hand = t
  const what = b.dataset.do
  if (+what && state !== 'in') return state === 'ashore' || say('水草还缠着，等一下。')
  does[what](b)
  if (state !== 'ashore') tells()
})
$('[data-do="quiet"]').setAttribute('aria-pressed', quiet)

if (given && !found) say('塘号看不懂，开了片新的。')
joins()
requestAnimationFrame(step)
setTimeout(() => sound.stock(Array.from({ length: w.sounds() }, (_, i) => w.stock(i))), 1500)
