// The page around the duck: taskbar, wallpaper, windows, notes. The duck itself is in gaga.js, its menu in menu.js.
import { gaga } from './gaga.js'
import { menus } from './menu.js'
import * as strip from './ages.js'
import * as pond from './town.js'

const $ = (s, at = document) => at.querySelector(s)
const $$ = (s, at = document) => [...at.querySelectorAll(s)]
const root = document.documentElement
const clamp = (v, a = 0, b = 1) => Math.min(Math.max(v, a), b)
const mix = (a, b, k) => a + (b - a) * k
const ease = k => k * k * (3 - 2 * k)

/// On a wide screen with a mouse the bar and the duck come along when people scroll (see the end of style.css).
const along = window.matchMedia('(min-width: 1000px) and (hover: hover) and (pointer: fine)')
const still = window.matchMedia('(prefers-reduced-motion: reduce)')
const touch = window.matchMedia('(hover: none)')

/// Numbers of the menu, see crates/core/src/menu.rs.
const DO = { hide: 1, show: 4, up: 7, rope: 8, snacks: 9, mute: 24, loud: 26, meal: 40, hours: 100, days: 101, evening: 102, morning: 103, now: 104, home: 105, eve: 106, dress: 109, deeds: 160 }

const store = {
  get(k) { try { return localStorage.getItem(k) ?? '' } catch { return '' } },
  set(k, v) { try { localStorage.setItem(k, v) } catch { /* it forgets, that is all */ } },
}

// ---- a line that tells what has happened ----
const toast = $('.toast')
let toasted = 0, about = null
/// `at`: the button on the bar that this is about. Then it stands beside that and points at its picture.
const say = (text, more, act, at) => {
  clearTimeout(toasted)
  // Its lines end where one breathes, in every browser: each of these is a box of its own.
  toast.replaceChildren(...(text.match(/[^，。；]+[，。；]*/g) ?? []).map(part => {
    const s = document.createElement('span')
    s.textContent = part
    return s
  }))
  if (more) {
    const b = document.createElement('button')
    b.type = 'button'
    b.textContent = more
    b.onclick = () => { toast.classList.remove('up'); act() }
    toast.append(b)
  }
  about = at
  toast.classList.toggle('at', !!at)
  toast.style.cssText = at ? point(at) : ''
  toast.classList.add('up')
  toasted = setTimeout(() => toast.classList.remove('up'), 2600 + text.length * 90 + (more ? 2500 : 0))
}
/// Where that is, as a style for the line: above the button, or below it where the button is at the top.
const point = at => {
  const b = at.getBoundingClientRect(), p = $('img', at).getBoundingClientRect(), wide = toast.offsetWidth
  // On a phone that button may have been scrolled away: then it comes back.
  const off = b.bottom < 0 ? window.scrollY : 0
  if (off) window.scrollTo({ top: 0 })
  const under = b.top + off < window.innerHeight / 2, left = clamp((b.left + b.right - wide) / 2, 12, window.innerWidth - wide - 12)
  toast.classList.toggle('under', under)
  const [top, bottom] = under ? [`${b.bottom + off + 18}px`, 'auto'] : ['auto', `${window.innerHeight - b.top + 18}px`]
  return `left: ${left}px; top: ${top}; bottom: ${bottom}; translate: none; --tip: ${(p.left + p.right) / 2 - left}px`
}
// It goes along when the window gets another size, or the telephone is turned round. (Not when people have scrolled that button away
// since: they are not to be taken back there.)
window.addEventListener('resize', () => { if (about?.getBoundingClientRect().bottom > 0) toast.style.cssText = point(about) })

// ---- its desktop ----
const stage = $('.stage'), bar = $('.bar'), chips = $('.chips'), main = $('main'), hello = $('.hello'), egg = $('.egg')
/// What it stands on: on a phone the row of buttons, otherwise the whole bar.
const ledge = () => getComputedStyle(bar).display === 'contents' ? chips : bar
/// A game is on: so far had people scrolled when it began, or less far since. All who play are to be in the window then, wherever
/// people scroll to: they do not move with the page (see the style sheet), and the buttons may be out of sight. Only when people scroll
/// back they come down to those (see `sink`).
let playing = null
const ground = () => {
  const top = ledge().getBoundingClientRect().top + 3
  if (playing === null || along.matches) return top - stage.getBoundingClientRect().top
  return clamp(top + window.scrollY - playing, Math.min(490, window.innerWidth * 0.8, window.innerHeight + 3 - ledge().offsetHeight), window.innerHeight)
}
/// Where people choose how it feels (see pick.js) nothing is to lie over the card, on a phone: there its desktop begins below
/// that, and one that has been set to be big (1.34 times, `UNITS` in pet.rs) is no bigger than the room there. The same goes for the
/// button for the download while it has its bath: for a while all the water is above its head then, and what it says about that is not to
/// be higher still.
let card = null
const roof = () => {
  const over = under() && playing === null && (card ?? (duck?.act === 'bath' && $('.cta', hello)))
  return over ? over.getBoundingClientRect().bottom + 4 - stage.getBoundingClientRect().top : 0
}
// (When they do something together that button goes up, see the style sheet: here it has arrived.)
$('.get', hello).addEventListener('transitionend', e => { if (duck && e.propertyName === 'translate') duck.fit() })
const bulk = () => card && under() && /^size 2$/m.test(duck?.memory ?? store.get('gaga')) ? 1.34 : 1
const slim = () => window.innerWidth < 900
/// A telephone held sideways, or a window as low as that: the duck does not stand under the words but beside them.
const lying = window.matchMedia('(min-width: 560px) and (max-width: 899px) and (max-height: 539px)')
const under = () => slim() && !lying.matches
/// 0: the first screen is all its own. 1: windows have come up, and it has stepped aside, as small as on a real desktop.
let apart = 0
/// How much bigger than on a real desktop it is, so far to the side, when nobody plays.
const usual = a => {
  // In 232 pixels there is room for a whole duck, in 365 also for the cloud of its bad days and for what it says above that.
  const least = (window.innerHeight < 540 ? 0.7 : 0.8) / bulk(), whole = ground() / 365
  if (slim()) return clamp(under() ? (ground() - hello.offsetTop - hello.offsetHeight) / 232 / bulk() : whole, least, Math.min(1.4, window.innerWidth / 300))
  const big = Math.min(clamp(Math.min(window.innerWidth / 1440, window.innerHeight / 900) * 1.62, 1.15, 2.1), Math.max(least, whole))
  return mix(big, clamp(big * 0.66, 0.9, 1.2), a)
}
/// Where the line about the download ends.
const written = () => {
  const line = document.createRange()
  line.selectNodeContents($('.fine', hello))
  return line.getBoundingClientRect().right
}
const zoom = () => {
  if (playing === null) return usual(apart)
  // In a game it stays as large as it is; or gets smaller where that keeps all of them just below the words: the rope goes up to 2.45
  // units (the count and the board over it may lie on the words: anybody can read them there), and snacks fly up to 4.05. (Any
  // smaller than that nobody could read what is written there.)
  const snacks = duck?.act === 'catch', size = usual(apart)
  if (under()) return clamp((ground() - hello.offsetTop - hello.offsetHeight + playing) / (snacks ? 405 : 245), 0.27, size)
  // Beside the words the snacks take 8.7 units, and are not to come down on the line about the download: there it is no bigger than
  // that allows, but at least as big as on a real desktop.
  return snacks ? clamp((window.innerWidth - written() - 24) / 866, Math.min(1, size), size) : size
}
const HERE = 0.74, HERE_SLIM = 0.66
/// In the margin it stands in the middle, or as far from the edge of the window as it needs to, also in a game: pushed back by
/// that edge, it would come home from there that much too far to the left.
const margin = () => Math.min((main.getBoundingClientRect().right + window.innerWidth) / 2, window.innerWidth - 100 * Math.max(1, usual(1)))
const spot = a => mix(window.innerWidth * HERE, margin(), a)

let duck = null, menu = null
const follow = () => {
  const y = window.scrollY, h = window.innerHeight, left = root.scrollHeight - h - y
  root.classList.toggle('scrolled', y > h * 0.6 && left > h * 0.7)
  // (Whoever goes back down without it does not need it any more.)
  way.hidden ||= along.matches || !rising && !inView()
  if (!duck) return
  const a = along.matches ? ease(clamp(Math.min(y, left) / (h * 0.7))) : 0
  if (Math.abs(a - apart) < 0.001) return
  const by = spot(a) - spot(apart)
  apart = a
  // It needs the most room beside it where it is biggest. So it moves to the margin when it is small already, and comes back from
  // there before it grows: else the edge of the window pushes it, and it stands that much too far to the left from then on.
  if (by < 0) duck.aside(by)
  duck.fit()
  if (by > 0) duck.aside(by)
}
let following = 0
/// A game began when the buttons were higher up in the window, and now people have scrolled back: all who play come down with them,
/// gently, and stand on them again. (Scrolled the other way, they stay in the window; see `playing`.)
let sinking = 0
const sink = (now, last = now, fast = 0) => {
  const to = Math.max(window.scrollY, 0), off = playing - to
  sinking = 0
  if (playing === null || off <= 0 || along.matches) return
  // (Like something that hangs on a soft spring: it sets off slowly, and does not swing past the end.)
  const dt = Math.min(now - last, 50) / 1000, both = fast + 16 * off, k = Math.exp(-16 * dt), left = (off + both * dt) * k
  playing = left < 0.5 && now > last ? to : to + left
  duck.fit()
  sinking = requestAnimationFrame(then => sink(then, now, (fast - 16 * both * dt) * k))
}
window.addEventListener('scroll', () => {
  following ||= requestAnimationFrame(() => { following = 0; follow() })
  sinking ||= requestAnimationFrame(sink)
}, { passive: true })

/// Is the duck in the window, or has the first screen been scrolled away?
const inView = () => along.matches || window.scrollY < window.innerHeight * 0.4
/// It just stands there and has nothing to do.
const idles = () => ['idle', 'gesture', 'hello'].includes(duck.act)
/// Brings the first screen back when the duck lives only there, and waits until the page rests: by where the buttons are then a
/// game measures its stage. A browser takes up to a second for that, and a finger may hold it up on the way: then it jumps.
const come = () => new Promise(there => {
  if (inView()) return there()
  window.scrollTo({ top: 0 })
  let last = window.scrollY, moved = performance.now()
  const look = now => {
    const y = window.scrollY
    if (y < 1) return there()
    if (y !== last) [last, moved] = [y, now]
    else if (now - moved > 250) window.scrollTo({ top: 0, behavior: 'instant' })
    requestAnimationFrame(look)
  }
  requestAnimationFrame(look)
})

// ---- what the clock shows, the wallpaper shows (`clock` and `real` stand in index.html) ----
const doc = $('.doc'), time = $('time'), sound = $('.sound'), peek = $('.peek'), more = $('.more'), coach = $('.coach'), back = $('.return')
let shown = ''
const mirror = s => {
  const is = [s.hour, s.minute, s.away >= 0, s.asleep, s.ahead !== 0, s.volume > 0, s.hidden, s.both].join()
  if (is === shown) return
  shown = is
  clock(s.hour, s.minute)
  time.title = s.ahead ? '它那边的时间' : ''
  const turned = s.ahead !== 0 && !root.classList.contains('is-ahead')
  root.classList.toggle('is-away', s.away >= 0)
  root.classList.toggle('is-asleep', !!s.asleep)
  root.classList.toggle('is-ahead', s.ahead !== 0)
  root.classList.toggle('is-both', !!s.both)
  // On a telephone the button that turns its clock back comes in beyond the edge of the screen: the row moves on until all of that is there.
  const over = turned ? $('.when-ahead', chips).getBoundingClientRect().right + 20 - chips.getBoundingClientRect().right : 0
  if (over > 0) chips.scrollBy({ left: over, behavior: still.matches ? 'auto' : 'smooth' })
  sound.setAttribute('aria-pressed', s.volume > 0)
  sound.lastElementChild.textContent = s.volume > 0 ? '有声' : '静音'
  peek.setAttribute('aria-pressed', !s.hidden)
  peek.lastElementChild.textContent = s.hidden ? '叫它出来' : '藏起来'
}

/// A year is seen out only as long as it is nearly over: from New Year's Day on that button would only take room.
const eve = $('.eve'), late = () => { eve.hidden = new Date().getMonth() < 11 }
late()
/// Where no duck lives, not yet or not any more, the time is the real one.
setInterval(() => {
  late()
  if (duck && back.hidden && !root.classList.contains('broken')) return
  shown = time.title = ''
  real()
}, 5000)

const TOLD = {
  [DO.hours]: '三小时过去了。', [DO.evening]: '天黑了。', [DO.morning]: '天亮了。', [DO.now]: '回到现在。', [DO.eve]: '离新年还有十秒。',
}
/// So many minutes, as people say it.
const passed = n => n < 1 ? '' : `${n < 60 ? `${n} 分钟` : '一小时'}过去了。`
/// A line of the menu, wherever it was chosen. `on`: that has turned its clock on by so many minutes.
const told = (id, on) => {
  if (id === DO.days) return say('三天没人理它。碰一下就留得住；不碰，它一会儿就出门散心。')
  // How long it would still have stayed away is different every time.
  const what = id === DO.home ? passed(on) : TOLD[id]
  if (what === undefined) return
  // It takes that in with its next breath: puts its board away, yawns, rubs its eyes. Only then it can say how it is.
  const press = presses
  setTimeout(() => { if (press === presses && back.hidden) say(what + duck.how()) }, 200)
}

// ---- what is kept, and two pages at once ----
/// When people had last done something for it, as far as the duck of this page knows. That stands below what it remembers.
let cared = 0
/// Of what is kept: when people last did something for it, and until when it lived. A clock that was wrong for a day must not
/// count for ever: what is still to come is as good as nothing.
const times = text => ['cared', 'last'].map(name => {
  const t = +(text.match(new RegExp(`^${name} (.*)$`, 'm'))?.[1] ?? 0)
  return t < Date.now() / 1000 + 60 ? t : 0
})
const own = () => `${duck.memory.replace(/^cared .*\n/gm, '')}cared ${Math.max(cared, duck.cared)}\n`
/// The page on which people last did something for it decides. Where they have done nothing on either, it is the one that has
/// lived longer (by more than the moment between two looks at the clock).
const newer = text => {
  const [a, b] = times(text), [c, d] = times(own())
  return a > c || a === c && b > d + 10
}
const keep = () => { if (!newer(store.get('gaga'))) store.set('gaga', own()) }
/// Hatches it anew, if it had left or if another page has gone on with it since: then it remembers what the one over there
/// does. Not while people hold it or play with it here.
const renew = async left => {
  await born
  const text = store.get('gaga'), other = newer(text)
  if (!left && (!other || document.hidden || duck.state.held || playing !== null || !back.hidden)) return
  if (other) [cared] = times(text)
  await duck.again(other ? text : undefined)
}
/// Whoever wants something of it wants it to be there. When it had left, that takes a moment.
let born = null
const bring = async () => {
  if (!back.hidden) {
    back.hidden = true
    born = renew(true)
  }
  await born
  if (duck.state.hidden) duck.command(DO.show)
}
/// Just coming home through the reeds it can do nothing yet; in a moment it can.
const arrive = async () => {
  const since = performance.now()
  while (duck.state.away === 0 && performance.now() - since < 5000) await new Promise(requestAnimationFrame)
}
/// Fingers tap twice where once would do. By then the page is on its way up, and the second tap falls on whatever comes by there:
/// another card, a button, the duck. For that moment nothing in this place is meant.
let tap = null, rolls = null
for (const what of ['pointerdown', 'click']) window.addEventListener(what, e => {
  if (rolls && performance.now() - rolls.at < 700 && Math.hypot(e.clientX - rolls.x, e.clientY - rolls.y) < 40) {
    e.preventDefault()
    e.stopImmediatePropagation()
  } else if (what === 'click') tap = e.detail ? { x: e.clientX, y: e.clientY, at: performance.now() } : null
}, true)
/// Where the duck does not come along, a card further down takes people up to it. For as long as they stay up there one button takes them
/// back to that card, and where it has several scenes another one brings the next: until they choose something else up there, for that
/// would be cut short by it.
const way = $('.way'), again = $('.again')
let rising = false, below = null
const passes = li => { again.hidden ||= li !== below }
$('.there').addEventListener('click', e => {
  enough(playing !== null)
  below.scrollIntoView({ block: 'center' })
  // For whoever has only keys: this button goes away now.
  if (!e.detail) $('button', below).focus({ preventScroll: true })
})
again.addEventListener('click', () => {
  if (twice(below)) return
  if (going()) enough()
  $('button', below).click()
})
/// People press one card after another: what they have pressed last is what comes. `here`: it has to be here for that. `li`: the card.
let presses = 0
const next = async (does, here = true, li = null) => {
  const press = ++presses
  if (!inView()) {
    rolls = tap
    // The stage of a game goes with the window: on the way up it would lie over everything.
    if (playing !== null) duck.perform('idle')
    if (li) {
      [rising, below, way.hidden, chips.scrollLeft] = [true, li, false, 0]
      again.hidden = !li.dataset.act?.includes('|')
    }
  }
  await come()
  rising = false
  if (press === presses) await bring()
  if (press === presses && here) await arrive()
  if (press === presses) return does()
}
/// A line of its menu, chosen on the page. If it is still saying hello, that is over then, with the button beside it.
const asked = async id => {
  const press = presses
  if (duck.words && idles() && (id === DO.meal || together(id))) await duck.perform('idle')
  if (press !== presses) return 0
  const on = duck.command(id)
  begins()
  keys()
  return on
}
/// The button for its wardrobe stands for all eight things in there: every press puts on the next one.
let worn = 0
const act = id => {
  if (id === DO.dress) id += worn++ % 8
  return next(async () => told(id, await asked(id)), id !== DO.home)
}
/// It does that before their eyes, whatever it was doing. If it cannot, they hear why.
const see = async does => {
  const press = presses, comes = await duck.perform(does)
  if (comes === false) excuse()
  // (What talks back, does that next: it is named last, "balk peeks,rope".)
  if (press === presses) comes ? begins([duck.act, does.split(',').at(-1)]) : takes(null)
  return comes
}
const excuse = () => {
  takes(null)
  if (duck.state.held) say('它在你手里呢。')
  else say(`它出门了。${duck.how()}。`, '它该到家了', () => act(DO.home))
}

/// What they do together is on, or it talks back before it begins.
const going = () => !!duck.state.plays || !!duck.state.both || duck.act === 'balk'
/// The cards of what they do together, and the act that each of them stands for. (The card called "belly" shows what a pinch does there.)
const deeds = $$('.deeds [data-do]'), named = li => li.dataset.clip === 'paint' ? 'belly' : li.dataset.clip
const cardOf = id => deeds.find(li => +li.dataset.do === id) ?? null
/// The card whose turn it is: what its clip shows, the duck itself does now, or will in a moment. Until that is over the clip rests, for
/// nobody is to wonder which of the two is the one that plays, and the card says where to look. `since`: when it was pressed; `asked`: the
/// duck has heard of it; `own`: the acts that belong to it; `begun`: it has been seen doing one of them; `until`: so long that may take, for
/// it may have to get up first, or to come home.
let turn = null
const takes = li => {
  const was = turn?.li
  turn = li && { li, since: performance.now() }
  for (const one of new Set([was, li])) if (one) {
    const on = one === li, stops = !one.dataset.act?.startsWith('daily')
    const sign = document.createElement('span'), where = document.createElement('i')
    sign.className = 'sign'
    where.textContent = along.matches ? '它在那边。' : '它在上面。'
    sign.append(where, ...stops ? ['再点一下，', document.createElement('wbr'), '收工。'] : [])
    one.classList.toggle('on', on)
    $('.sign', one)?.remove()
    if (on) $('p', one).append(sign)
    $('button', one).setAttribute('aria-label', `${$('h3', one).textContent}：${on && stops ? '收工' : '做一次看看'}`)
  }
  roll()
}
const begins = (own = turn && [named(turn.li), 'balk']) => { if (turn && !turn.begun) Object.assign(turn, { asked: true, own, until: performance.now() + 9000 }) }
/// Asked with every step of the duck. The sign goes where the duck is: that card has had its turn as soon as the duck does something else,
/// whoever wanted that, and if what they do together now has a card as well, it is the turn of that. `left`: the act that people have just
/// put an end to; it still clears that away.
let left = ''
const minds = () => {
  if (left !== duck.act) left = ''
  if (turn && !turn.asked) return
  if (turn?.own.includes(duck.act)) return turn.begun = true
  if (turn && !turn.begun && performance.now() < turn.until) return
  const li = !left && (duck.state.plays || duck.state.both) && deeds.find(li => named(li) === duck.act) || null
  if (!turn && !li) return
  takes(li)
  begins()
  if (li) turn.begun = true
}
/// A line of its menu is as good as the button for that on the bar.
const chosen = (id, on) => {
  presses++
  passes(cardOf(id))
  if (cardOf(id) || !turn?.begun) takes(cardOf(id))
  begins()
  told(id, on)
}
/// That is over, as if they had pressed its cross; `now`: and it does not take its time to clear away. Whoever has begun it with a key goes
/// on from there at once, and not only when everything has been cleared away.
const enough = now => {
  presses++
  left = duck.act
  now ? duck.perform('idle') : duck.stop()
  takes(null)
  if (document.activeElement === duck.canvas) starter?.focus({ preventScroll: true })
}
/// Whoever presses twice on something they do together wants to do it once. (Fingers do that, too, and not every browser counts it.)
const twice = li => !!li && turn?.li === li && performance.now() - turn.since < 600
/// The card whose turn it is has been pressed: that ends it. True if there is nothing more to do. (Where it wants nothing of people, its
/// next scene comes instead.)
const ends = li => {
  if (turn?.li !== li) return false
  if (twice(li) || !turn.begun) return true
  if (!going()) return false
  enough()
  return true
}

/// The button or the card on which somebody has begun to skip with the keyboard: there the space bar would only begin it again.
/// So it is left alone until the game is over. (`does`: the act that a card shows. It may talk back first, and skip then.)
/// `fresh`: the game for that is still to come, whatever is being cleared away.
let starter = null, fresh = false
const starts = (b, id, e, does = '') => {
  starter = !e.detail && (id === DO.rope || does.endsWith(',rope')) ? b : null
  fresh = true
}
/// While they skip the keys belong to the duck. That stands at the end of the page: with Tab, too, people go on from where they have begun.
const keys = () => {
  if (playing === null) return
  fresh = false
  if (starter) duck.canvas.focus({ preventScroll: true })
}
document.addEventListener('keydown', e => {
  if (e.key === 'Tab' && document.activeElement === duck?.canvas) starter?.focus({ preventScroll: true })
}, true)
const play = on => {
  // (Where the buttons are out of sight nothing can stand on them. Then it is as if people had scrolled back.)
  playing = on ? inView() ? window.scrollY : 0 : null
  root.classList.toggle('plays', on)
  duck.fit()
  roll()
  if (on) return keys()
  if (document.activeElement === duck.canvas) starter?.focus({ preventScroll: true })
  if (!fresh) starter = null
}
const together = id => id === DO.rope || id === DO.snacks || id >= DO.deeds
for (const b of $$('.chips [data-do]')) b.addEventListener('click', e => {
  const id = +b.dataset.do, li = cardOf(id)
  if (together(id) && (e.detail > 1 || twice(li))) return
  starts(b, id, e)
  if (!duck) return
  passes(li)
  if (li || !turn?.begun) takes(li)
  act(id)
})
// A button of which a strip is in sight counts as seen for the browser. For whoever goes along the row with the keyboard it moves on until all of
// that button is there, and its ring.
chips.addEventListener('focusin', e => { if (e.target.matches(':focus-visible')) e.target.scrollIntoView({ block: 'nearest', inline: 'nearest' }) })
sound.addEventListener('click', () => {
  if (!duck) return
  const loud = duck.state.volume > 0
  duck.command(loud ? DO.mute : DO.loud)
  if (!loud) duck.sound('Quack')
})
peek.addEventListener('click', () => duck && (duck.state.hidden ? duck.command(DO.show) : duck.command(DO.hide)))

// ---- first steps ----
const learnt = () => +store.get('gaga-steps')
const STEPS = [() => '按住它的脸，往外拉', () => '再拉远点，整只拎起来', () => touch.matches ? '点「⋯」，有吃的' : '点右键，有吃的']
let lesson = Math.min(learnt(), STEPS.length), ready = 0
const learn = n => {
  if (lesson !== n) return
  lesson++
  store.set('gaga-steps', lesson)
  coach.hidden = true
  ready = performance.now() + 1600
}
/// How big the hint is, and between which heights it may hang: not over the words, and not over the report. In a wide window
/// the words are on the left of it: where it would reach them (left of `words`) it goes below them. In a low one, however
/// wide, there is no room below: there it hangs beside the `lines`, of which the longest comes first. Asked for only when
/// something has changed, because every answer makes the browser arrange the whole page first.
let sign = null
const measure = () => {
  const high = coach.offsetHeight, top = hello.offsetTop + hello.offsetHeight + 8, over = doc.offsetTop - high - 8, below = doc.offsetTop + doc.offsetHeight + 8
  const room = !slim() && top + high + 3 <= ground(), words = room ? hello.offsetLeft + hello.offsetWidth + 8 : 0, y = stage.getBoundingClientRect().top
  const lines = (room || under() ? [] : $$('h1 > span, .who, .cta, .send, .fine', hello)).map(e => {
    const text = document.createRange()
    text.selectNodeContents(e)
    const r = (e.matches('.cta, .send') ? e : text).getBoundingClientRect()
    return { from: r.top - y - high, to: r.bottom - y, end: r.right + 6 }
  }).sort((a, b) => b.end - a.end)
  sign = { wide: coach.offsetWidth, high, words, lines, top, from: under() ? top : doc.offsetHeight ? below : 0, to: slim() && doc.offsetHeight ? over : 1e5 }
}
window.addEventListener('resize', () => { sign = null })
/// Where it hangs when the duck stands there: beside the cheek it speaks of where there is room, on a phone over the report.
const hang = s => {
  const u = s.unit
  let x = clamp(s.x - 0.84 * u - sign.wide, 10, window.innerWidth)
  const from = x < sign.words ? Math.max(sign.top, sign.from) : sign.from
  let y = clamp(slim() ? s.y - 1.86 * u - sign.high : s.y - 1.22 * u - 0.5 * sign.high, from, Math.max(from, sign.to))
  // Between a line and the button above the duck; where it does not fit in there, above the line.
  const button = s.x + 0.62 * u - 4
  for (const l of sign.lines) if (y > l.from && y < l.to) {
    if (l.end + sign.wide < button) x = Math.max(x, l.end)
    else y = l.from
  }
  // (And how far it reaches behind the duck there.)
  return { x, y, behind: y + sign.high > s.y - 1.8 * u ? x + sign.wide - s.x + 0.84 * u : 0 }
}
const beside = s => {
  // (A rope goes round there, its own one as well.)
  const u = s.unit, on = duck.here && s.away < 0 && !s.plays && duck.act !== 'rope'
  // While it is out, fingers find a letter, a snack and a lamp for it only here: then the button is beside its nest, over the
  // place of the lamp. (A letter that is open keeps away from there: `clear` in acts/away.rs knows the same numbers.)
  const out = duck.here && duck.act === 'away' && touch.matches
  // (Where the duck is small, the cross of what they do together is right beside that button: then only the cross is there. And when it has
  // come nearer, to have its belly painted, its head is where that button was.)
  more.hidden = !on && !out || s.both && (u < 100 || duck.act === 'belly')
  if (on) more.style.transform = `translate(${clamp(s.x + 0.62 * u, 8, window.innerWidth - 52)}px, ${Math.max(s.roof + 8, s.y - 2.05 * u - 12)}px)`
  if (out) {
    // (The nest and all around it move in from an edge that is too near, and up from the ground: `fit` in away/camp.rs.)
    const aside = Math.max(1.52 * u - s.x, 0) + Math.min(window.innerWidth - 1.42 * u - s.x, 0), up = s.y + 0.44 * u - ground()
    const x = s.x + clamp(aside, -1.2 * u, 1.2 * u) + 1.1 * u - 22, y = s.y - clamp(up, 0, 0.6 * u) - 0.72 * u - 48
    more.style.transform = `translate(${clamp(x, 8, window.innerWidth - 52)}px, ${Math.max(8, y)}px)`
  }
  const teach = on && !duck.words && lesson < STEPS.length && !s.asleep && !s.held && apart < 0.5 && !menu.shown && performance.now() > ready && idles()
  if (coach.hidden === teach) {
    coach.hidden = !teach
    // (Each of its two halves stays in one piece.)
    if (teach) coach.replaceChildren(...STEPS[lesson]().match(/[^，]+，?/g).flatMap(half => [Object.assign(document.createElement('span'), { textContent: half }), document.createElement('wbr')]))
    sign = null
  }
  if (!teach) return
  if (!sign || Math.abs(sign.unit - u) > 1) {
    // Where it would hang behind the duck it takes two lines. Beside the biggest duck on a small telephone there is no room for them
    // either: then it is not there.
    coach.style.width = ''
    measure()
    if (hang(s).behind > 5) {
      coach.style.width = 'min-content'
      measure()
    }
    coach.style.visibility = hang(s).behind > 14 ? 'hidden' : ''
    sign.unit = u
  }
  const { x, y } = hang(s)
  coach.style.transform = `translate(${x}px, ${y}px)`
}

// ---- it is here ----
/// Its egg lies where it will stand and is as big as the one it hatches from: 1.5 units high (crates/core/src/props/egg.rs).
/// The style sheet can only come near that.
const lay = () => {
  if (duck) return
  egg.style.setProperty('--u', `${100 * zoom()}px`)
  egg.style.setProperty('--floor', `${egg.parentNode.clientHeight - ground()}px`)
}
lay()
window.addEventListener('resize', lay)
/// Turned round, a telephone has another place for it than the one that it has come to (see `wake`). It moves over with all that it is
/// doing: else what it has come nearer for, or holds, lies over the words and buttons there. (To the left it goes before the page has its
/// new size, like in `follow`: else the edge of that pushes it, and it stands too far to the left.)
let upright = under(), across = window.innerWidth
window.addEventListener('resize', () => {
  const was = across, by = (under() ? HERE_SLIM : HERE) - (upright ? HERE_SLIM : HERE)
  upright = under()
  across = window.innerWidth
  if (!duck || !by) return
  if (by < 0) duck.aside(by * was)
  duck.fit()
  if (by > 0) duck.aside(by * across)
})
document.fonts?.ready.then(lay)
/// The shell fades under it while it grows from the size of the egg to its own.
const out = () => {
  egg.classList.add('done')
  setTimeout(() => egg.remove(), 300)
  // (Unless it comes home just now, or sits on an egg of its own.)
  if (still.matches || duck.act !== 'hello') return
  const transformOrigin = `${duck.state.x}px ${duck.state.y}px`
  duck.canvas.animate([{ scale: 0.72 }, { scale: 1.05, offset: 0.55 }, { scale: 1 }].map(k => ({ ...k, transformOrigin })), { duration: 360, easing: 'ease-out' })
}
const open = (at, from, keys) => { learn(2); menu.open({ ...at, from, keys }) }
const wake = async () => {
  const kept = store.get('gaga')
  // Whoever has ?pick behind the address chooses how it feels and how it sounds.
  const choose = new URLSearchParams(location.search).has('pick') ? await import('./pick.js').then(m => m.pick(hello, stage), () => null) : null
  card = $('.pick')
  if (card) lay()
  // (What it does may hang over the row of buttons on a telephone, which take presses all the same: between them and the words there
  // is no room to go up.)
  duck = await gaga(stage, { program: PROGRAM, ground, roof, zoom, hangs: under, x: under() ? HERE_SLIM : HERE, kept })
  ;[cared] = times(kept)
  menu = menus(duck, chosen)
  window.gaga = duck                            // for the curious, and for tools/og.py
  duck.on('step', s => { mirror(s); beside(s); minds() })
  duck.on('menu', at => open(at))
  duck.on('game', play)
  // It was between their fingers, and not the cloth of a game; and no finger that only taps slips by a fifth of a unit.
  duck.on('pull', far => { if (far > 0.2 && duck.act === 'held') learn(0) })
  duck.on('act', a => {
    if (a === 'carry') { learn(0); learn(1) }
    if (a === 'bath' || duck.state.roof && !card) duck.fit()
  })
  duck.on('ask', what => {
    mirror(duck.state)
    if (what === 'save') keep()
    // (It may have been made bigger or smaller.)
    if (what === 'save' && card) duck.fit()
    if (what === 'help') touch.matches ? $('#fingers').scrollIntoView({ block: 'center' }) : $('#how').scrollIntoView()
    if (what === 'hide') say('藏好了。想它了，点这颗鸭子头。', '', null, peek)
    // (Out again, it is not there any more.)
    if (what === 'show' && toast.classList.contains('at')) toast.classList.remove('up')
    if (what === 'quit') {
      keep()
      // (Told to go twice, it is gone in the middle of it.)
      left = duck.act
      takes(null)
      more.hidden = coach.hidden = true
      back.hidden = false
      back.style.transform = `translate(${duck.state.x - back.offsetWidth / 2}px, ${duck.state.y - back.offsetHeight - 14}px)`
    }
    if (what === 'broken') fail()
  })
  mirror(duck.state)
  choose?.(duck)
  // Two parts that build themselves, each as soon as it is done (`READY` in its file).
  const kit = { say, next, see, act, copy }
  if (strip.READY) strip.ages(duck, kit)
  if (pond.READY) pond.town(duck, kit)
  $('#ages').hidden = !strip.READY
  $('#town').hidden = !pond.READY
  out()
  follow()
  more.addEventListener('click', e => {
    const b = more.getBoundingClientRect()
    menu.shown ? menu.close(true) : open({ x: b.right + 6, y: b.top }, more, e.detail === 0)
  })
  back.addEventListener('click', bring)
  document.addEventListener('pointermove', e => {
    const s = duck.state
    root.classList.toggle('near-duck', Math.hypot(e.clientX - s.x, e.clientY - s.y + s.unit) < 2.1 * s.unit)
  }, { passive: true })
  document.removeEventListener('click', hear)
  if (HEARD) {
    HEARD.classList.remove('heard')
    HEARD.click()
  }
  setInterval(keep, 60000)
  window.addEventListener('pagehide', keep)
  document.addEventListener('visibilitychange', () => { if (document.hidden) keep(); else born = renew() })
  window.addEventListener('storage', e => { if (e.key === 'gaga') born = renew() })
}
/// No duck today, for whatever reason: its picture stands in, and everything else on the page still works.
const fail = () => {
  takes(null)
  egg.innerHTML = '<img src="img/portrait.webp" alt="GAGA">'
  egg.className = 'egg stand-in'
  if (!egg.isConnected) $('.desk').append(egg)
  root.classList.add('broken')
}
wake().catch(e => { console.error(e); fail() })

// ---- the big words are soft, all but two ----
for (const b of $$('.soft b')) {
  const off = () => b.classList.remove('in')
  b.addEventListener('pointerdown', () => b.classList.add('in'))
  for (const what of ['pointerup', 'pointerleave', 'pointercancel']) b.addEventListener(what, off)
}
const hard = $('.hard')
hard.addEventListener('click', () => {
  hard.classList.remove('in')
  hard.offsetWidth                              // so that it can begin again
  hard.classList.add('in')
  duck?.play('react beak')
})

// ---- the weekly report ----
const max = $('.max'), paper = $('.paper')
if (along.matches) paper.contentEditable = 'true'
const full = yes => {
  if (doc.classList.contains('full') === yes) return
  const b = doc.getBoundingClientRect()
  doc.style.setProperty('--from', `${b.top}px ${window.innerWidth - b.right}px ${window.innerHeight - b.bottom}px ${b.left}px`)
  doc.classList.toggle('full', yes)
  max.textContent = yes ? '退出全屏' : '全屏'
  root.style.overflow = yes ? 'hidden' : ''
  duck?.hush(yes)
}
max.addEventListener('click', () => full(!doc.classList.contains('full')))
// Esc puts away what lies on top: the menu (that does so itself), the report, and then a game. For whoever has only a keyboard
// that is the way out of it: its cross can be reached with a hand only. (Asked for before the menu has heard of the key.)
document.addEventListener('keydown', e => {
  if (e.key !== 'Escape' || e.isComposing || menu?.shown) return
  if (doc.classList.contains('full')) full(false)
  else if (duck) enough()
}, true)

// ---- the windows ----
/// Which clips there are, and the sounds that belong to them: tools/clips.py writes this list. Nobody waits for it.
let clips = null
const list = () => clips ??= fetch('clips/cues.json').then(r => r.ok ? r.json() : {}).catch(() => ({}))
/// They begin when they come into view and rest when they leave it. The one of the card whose turn it is rests as well; and all of them do
/// while a game goes over the page.
const inSight = new Set()
const roll = (some = inSight) => {
  for (const v of some) {
    if (!inSight.has(v) || playing !== null || v.parentNode === turn?.li) v.pause()
    else if (!still.matches) v.play().catch(() => {})
  }
}
const watch = new IntersectionObserver(all => {
  for (const { target: v, isIntersecting: on } of all) {
    if (on && !v.src) v.src = `clips/${v.dataset.clip}.mp4`
    on ? inSight.add(v) : inSight.delete(v)
  }
  roll(all.map(e => e.target))
}, { rootMargin: '80px' })
/// A little earlier each gets its first picture. Where no clip has been made, the duck's portrait stands in.
const near = new IntersectionObserver(all => {
  for (const { target: li, isIntersecting: on } of all) if (on) {
    near.unobserve(li)
    list().then(has => {
      const { clip } = li.dataset
      if (!has[clip]) return li.classList.add('bare')
      const v = document.createElement('video')
      Object.assign(v, { muted: true, loop: true, playsInline: true, preload: 'none', poster: `clips/${clip}.webp` })
      v.dataset.clip = clip
      v.setAttribute('aria-hidden', 'true')
      li.append(v)
      watch.observe(v)
    })
  }
}, { rootMargin: '300px' })
/// Shows a clip from its beginning, with its sounds.
const show = async v => {
  if (!v.src) v.src = `clips/${v.dataset.clip}.mp4`
  v.currentTime = 0
  v.play().catch(() => {})
  duck?.still()
  const cues = (await list())[v.dataset.clip], late = v.currentTime
  for (const [t, sound, pitch, gain, pull] of cues) if (t >= late) duck?.sound(sound, { pitch, gain, pull, delay: t - late })
}
for (const li of $$('[data-clip]')) {
  const { act: scenes = '', do: id, feel } = li.dataset, deed = !!li.closest('.deeds')
  // Of several scenes the next one comes with every press.
  const acts = scenes.split('|')
  const b = document.createElement('button')
  b.type = 'button'
  b.setAttribute('aria-label', `${$('h3, h4', li).textContent}：做一次看看`)
  li.append(b)
  near.observe(li)
  b.addEventListener('click', e => {
    const v = $('video', li)
    if (!duck || root.classList.contains('broken')) return v && show(v)
    if (deed && (e.detail > 1 || ends(li))) return
    const does = acts.shift()
    acts.push(does)
    starts(b, +id, e, does)
    takes(deed ? li : null)
    if (li.parentNode.className === 'day') return next(() => day(+id, +feel, does), true, li)
    // (A meal, or something to do together.)
    if (id) return next(() => duck.state.away >= 0 ? excuse() : asked(+id), true, li)
    // (Fingers cannot rest on its face: for them the card is the only way into that one, so it always begins it.)
    // Where the duck is out of sight, the clip shows what a pinch does. (All the others are worth a way back up to it.)
    if (!v || along.matches || !li.closest('#play') || li.dataset.clip === 'stare') return next(() => see(does), true, li)
    // The stage of a game is in sight wherever they are: that is rolled up first.
    presses++
    if (playing !== null) duck.perform('idle')
    show(v)
  })
}
/// The hours of its day: those of the menu's time machine, and one mood that would take half a day.
const day = async (id, feel, does) => {
  const s = duck.state, away = s.away >= 0
  if (feel) {
    if (away || s.held) return excuse()
    duck.feel(feel)
    if (await see(does)) say(`半天没人理它。${duck.how()}`)
    return
  }
  if (id === DO.home && !away) return see('back')
  if (id === DO.now) {
    if (sky(s.hour) === 'night') {
      const to = sky(new Date().getHours()) === 'night' ? DO.morning : DO.now
      told(to, duck.command(to))
    }
    return see('gesture toes')
  }
  if (id === DO.days && away) return say(duck.how())
  // Out of its bed it gets up, and that is all it has to do. If it was up already, it stretches as in the clip.
  const up = id === DO.morning && !away && !s.asleep
  told(id, duck.command(id))
  if (up) return see('gesture wingsup')
}

// ---- the notes ----
const info = $('.info'), run = $('.run')
info.addEventListener('click', () => {
  info.hidden = true
  $('.known').hidden = run.hidden = false
  run.focus({ preventScroll: true })
})
run.addEventListener('click', () => {
  say('就是这样。真的那次，它就出来了。')
  duck?.play('react wing')
  info.hidden = false
  $('.known').hidden = run.hidden = true
})
const copy = async (text, done) => {
  try {
    await navigator.clipboard.writeText(text)
    say(done)
  } catch {
    say(text)
  }
}
$('.copy').addEventListener('click', e => copy(e.currentTarget.dataset.copy, '复制好了，粘到资源管理器的地址栏里就能打开。'))
for (const b of $$('.send')) b.addEventListener('click', async () => {
  const url = $('meta[property="og:url"]').content
  if (navigator.share) await navigator.share({ title: document.title, url }).catch(() => {})
  else copy(url, '链接复制好了，发给电脑就行。')
})
for (const a of $$('a[download]')) a.addEventListener('click', () => {
  duck?.play('react wing')
  say('在下载了。弹出蓝框的话，', '这样点', () => $('#how').scrollIntoView())
})
