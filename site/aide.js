// The duck lends an assistant its body: what that answers comes out of a bubble over its head, and a small round button beside it
// lets people talk to it. Goes into any page that has the duck (gaga.js); needs nothing else but aide.css, and asks nobody anything.
//
//   import { aide } from './aide.js'
//   const helper = aide(duck, stage, { label: '和助手说话', open: from => {} })      // from: 'button' | 'bubble' | 'ask'
//   helper.state('running', { tool: '查日程' })   idle thinking running (preparing) writing retry waiting ok stopped error
//   helper.say(text, { done })                    all of the answer so far; as often as you like
//   helper.ask(text)                              it waits for a nod
//   helper.clear()   helper.button(show)   helper.close()

/// What stands in the bubble, in small letters, and what somebody hears who does not see it.
const NOTES = { thinking: '在想', running: '在办', writing: '在写', retry: '再试一次', waiting: '等你点头', ok: '办好了', stopped: '停下了', error: '出岔子了' }
/// It goes on until something else comes. (The others are over by themselves.)
const BUSY = ['thinking', 'running', 'writing', 'retry', 'waiting']
const SVG = 'http://www.w3.org/2000/svg'
/// From the edges of its stage; between the bubble and the head; how wide the button is.
const EDGE = 10, GAP = 16, ROUND = 44
/// Room for a whole bubble, for one that has to do, and beside the duck.
const ROOMY = 190, TIGHT = 110, WIDE = 250
/// It acts higher than it stands, and that is to be seen under the bubble: a hop, tiptoes, smoke (crates/core/src/acts/aide.rs). In duck units.
const LIFT = { ok: 0.1, waiting: 0.14, error: 0.7 }

const clamp = (v, a, b) => Math.max(a, Math.min(b, v))
const make = (tag, name, text) => {
  const e = document.createElement(tag)
  e.className = `gaga-aide-${name}`
  if (text) e.textContent = text
  return e
}
const draw = (tag, set, ...inside) => {
  const e = document.createElementNS(SVG, tag)
  for (const k in set) e.setAttribute(k, set[k])
  e.append(...inside)
  return e
}
/// Only writes what is new: the browser counts every write.
const put = (e, text) => { if (e.textContent !== text) e.textContent = text }

/// A link that may be pressed, or nothing.
const link = address => {
  let to
  try { to = new URL(address) } catch { return null }
  // (What stands before an @ there looks like the name of a place, and is none.)
  if (!/^https?:$/.test(to.protocol) || to.username || to.password) return null
  const a = make('a', 'link', address)
  a.href = to.href
  a.target = '_blank'
  a.rel = 'noopener noreferrer'
  return a
}
/// One line of an answer: words, and links among them. `open`: its end may still be in the middle of an address.
const line = (text, open) => {
  const out = []
  let from = 0
  for (const m of text.matchAll(/https?:\/\/[\x21-\x7e]+/gi)) {
    let address = m[0].replace(/[.,;:!?'"*>\]}]+$/, '')
    if (!address.includes('(')) address = address.replace(/\).*$/, '')
    const end = m.index + address.length, a = open && m.index + m[0].length === text.length ? null : link(address)
    if (!a) continue
    out.push(text.slice(from, m.index), a)
    from = end
  }
  return [...out, text.slice(from)].filter(Boolean)
}

export function aide(duck, stage, { label = '和助手说话', open = () => {} } = {}) {
  // ---- what there is ----
  const root = make('div', 'root'), bubble = make('div', 'bubble'), words = make('div', 'words'), dots = make('div', 'dots')
  const ask = make('div', 'ask'), question = make('p', 'question'), nod = make('button', 'nod', '去看看'), note = make('div', 'note')
  const button = make('button', 'button'), mark = make('span', 'mark', '?'), live = make('div', 'live')
  bubble.setAttribute('role', 'group')
  bubble.setAttribute('aria-label', '助手的话')
  // It lies above the duck, which leaves presses there alone (`ABOVE` in gaga.js).
  bubble.dataset.above = button.dataset.above = ''
  words.tabIndex = 0
  dots.setAttribute('aria-hidden', 'true')
  dots.append(make('i', 'dot'), make('i', 'dot'), make('i', 'dot'))
  nod.type = button.type = 'button'
  ask.append(question, nod)
  bubble.append(words, dots, ask, note)
  button.append(draw('svg', { viewBox: '0 0 24 24', 'aria-hidden': 'true' },
    draw('path', { d: 'M12 4c5 0 8.600 3 8.600 7.200S17 18.400 12 18.400c-.9 0-1.800-.1-2.600-.3L5 20.300l.8-3.700C4.300 15.300 3.400 13.400 3.400 11.200 3.400 7 7 4 12 4Z' }),
    ...[8, 12, 16].map(cx => draw('circle', { cx, cy: 11.3, r: 1.25 }))), mark)
  mark.setAttribute('aria-hidden', 'true')
  live.setAttribute('role', 'status')
  live.setAttribute('aria-live', 'polite')
  root.append(bubble, button, live)

  // ---- what it has been told ----
  /// `text`: the answer so far. `over`: it is complete. `shut`: the bubble has been put away until there is something new.
  let name = 'idle', tool = '', text = '', over = false, asks = '', shut = true, closed = false
  let frame = 0, timer = 0, last = ''
  /// However often it is told something, the page changes once a frame.
  const later = () => { if (!closed) frame ||= requestAnimationFrame(paint) }
  const news = opens => {
    if (opens) shut = false
    clearTimeout(timer)
    timer = 0
    later()
  }

  const state = (to, { tool: using = '' } = {}) => {
    if (closed) return
    if (to === 'preparing') to = 'running'
    if (to !== 'idle' && !NOTES[to]) to = 'idle'
    using = String(using ?? '').trim()
    if (to === name && using === tool) return
    const busy = BUSY.includes(to)
    if (to !== name) duck.aide(to)
    // What was said before belongs to something that is done with.
    if (busy && over) [text, over] = ['', false]
    if (!busy && text) over = true
    if (to !== 'waiting') asks = ''
    ;[name, tool] = [to, using]
    // (An answer that has been read and put away does not come back only because everything is done.)
    news(busy || to !== 'idle' && !(text && to === 'ok'))
  }
  const say = (all, { done = false } = {}) => {
    if (closed) return
    all = String(all ?? '')
    if (all === text && done === over) return
    // It goes on, so somebody has nodded.
    if (asks && all !== text) state('writing')
    ;[text, over] = [all, done]
    news(true)
  }

  // ---- the bubble ----
  /// What of the answer stands there: all of it, and where its last line begins. Lines before that do not change any more.
  let shown = '', begun = 0, closing = false, tail = [], follows = true, was = 0
  const write = () => {
    if (shown === text && closing === over) return
    if (!text.startsWith(shown)) {
      words.replaceChildren()
      ;[begun, tail, follows, was] = [0, [], true, 0]
    }
    for (const e of tail) e.remove()
    const lines = text.slice(begun).split('\n')
    lines.forEach((l, i) => {
      const end = i === lines.length - 1
      tail = line(end ? l : l + '\n', end && !over)
      words.append(...tail)
      if (!end) begun += l.length + 1
    })
    // (Strings have become nodes: those of the last line are at the end.)
    tail = tail.length ? [...words.childNodes].slice(-tail.length) : []
    ;[shown, closing] = [text, over]
    // It reads along, unless somebody has gone back to read something once more.
    if (follows) was = words.scrollTop = words.scrollHeight
  }
  let moved = -1e9, hovers = false
  const rolled = () => {
    const at = words.scrollTop
    if (words.scrollHeight - at - words.clientHeight < 14) follows = true
    else if (at < was - 1) [follows, moved] = [false, performance.now()]
    was = at
  }
  /// Somebody is at it.
  const read = () => hovers || document.hidden || performance.now() - moved < 4000 || !!bubble.querySelector(':focus-visible')
  const leave = () => {
    if (read()) return timer = setTimeout(leave, 1500)
    timer = 0
    shut = true
    later()
  }

  /// Everything that has come since the last frame.
  const paint = () => {
    frame = 0
    if (closed) return
    const busy = BUSY.includes(name), had = bubble.classList.contains('gaga-aide-up')
    const up = !shut && (busy || !!text || name !== 'idle')
    if (up) {
      write()
      put(question, asks)
      ask.hidden = !asks
      words.hidden = !text || !!asks
      dots.hidden = !!text || !!asks || !['thinking', 'writing'].includes(name)
      // While it writes, the words say that themselves.
      const quiet = name === 'idle' || name === 'writing' || name === 'thinking' && !text || asks || name === 'ok' && text
      put(note, quiet ? '' : NOTES[name] + (tool && name === 'running' ? `：${tool}` : ''))
      note.hidden = !note.textContent
      if (!had) {
        // It comes up where it belongs.
        ;[bw, bh, at] = [bubble.offsetWidth, bubble.offsetHeight, null]
        if (follows && text) was = words.scrollTop = words.scrollHeight
      }
      if (!timer && !asks && (!busy || text && over)) timer = setTimeout(leave, text ? clamp(3500 + text.length * 120, 5000, 60000) : 2600)
    }
    if (up !== had) {
      bubble.classList.toggle('gaga-aide-up', up)
      bubble.inert = !up
    }
    root.dataset.state = name
    const says = name === 'waiting' ? `${label}，它在等你点头` : label
    if (button.title !== says) {
      button.title = says
      button.setAttribute('aria-label', says)
    }
    // To be heard: what it is about, and the answer once that is complete. Never word by word.
    const heard = asks ? `等你点头：${asks}` : text && over ? text : name === 'idle' || name === 'writing' ? last : NOTES[name] + (tool && name === 'running' ? `：${tool}` : '')
    if (heard !== last) put(live, last = heard)
    place()
  }

  // ---- where it is ----
  let wide = stage.clientWidth, high = stage.clientHeight, bw = 0, bh = 0, seen = true
  /// `how` the bubble hangs, towards which `side`, on which `hand` the button is; `at`: where both are, seen from the duck. They go along with
  /// that at once, and change sides gently.
  let how = '', side = 0, hand = 0, at = null, then = 0
  const calm = window.matchMedia('(prefers-reduced-motion: reduce)')
  const set = (e, to) => { if (e.style.transform !== to) e.style.transform = to }
  const hang = where => { if (bubble.dataset.side !== where) bubble.dataset.side = where }
  const place = () => {
    if (closed) return
    const s = duck.state, u = s.unit
    // Not to be seen, in bed, out, or busy with people: then both are in the corner, where they are in nobody's way.
    const corner = !seen || !duck.here || !(u > 0) || s.away >= 0 || !!(s.asleep || s.hidden || s.plays || s.both)
    if (corner !== (how === 'corner')) {
      how = corner ? 'corner' : 'over'
      at = null
      if (corner) bubble.style.transform = button.style.transform = words.style.maxHeight = ''
      root.classList.toggle('gaga-aide-corner', corner)
    }
    if (corner) return hang('none')
    // (Where it peeps out from behind the edge of the screen it stands outside, and leans in: crates/core/src/acts/edge.rs.)
    const mid = clamp(s.x, -0.15 * u, wide + 0.15 * u)
    // ---- the button: beside its face, on the right if there is room for it (and lower where it holds up its question on that side)
    const room = wide - EDGE - ROUND - mid - u
    if (!hand || room < -2 || room > 24) hand = room < 0 ? -1 : 1
    // ---- the bubble: over its head, and over what it has to say itself (crates/core/src/bubble.rs); else beside it, or below it
    const own = duck.words ? (Math.ceil(duck.words.length / 9) * 20 + 50) * Math.max(1, u / 100) : 0
    const plays = duck.act === 'aide', stands = s.y - 2.05 * u - GAP - own, lift = plays && LIFT[name] * u || 0
    const roof = s.roof + EDGE, top = stands - lift - roof < ROOMY + 24 ? stands : stands - lift, floor = s.y + GAP, cheek = 0.95 * u + GAP
    const above = top - roof, below = high - EDGE - floor, beside = Math.max(mid, wide - mid) - cheek - EDGE, was = how
    how = above >= (was === 'over' ? ROOMY : ROOMY + 24) ? 'over' : beside >= WIDE ? 'beside' : above >= TIGHT || below < TIGHT ? 'over' : 'under'
    if (how !== was) at = null
    // (It hangs towards the middle, and does not change sides at every step there.)
    if (!side || Math.abs(s.x - wide / 2) > 30) side = s.x > wide / 2 ? -1 : 1
    let x, y, tip, most = high, by = s.y - (plays && name === 'waiting' && hand > 0 ? 0.42 : 1.3) * u - ROUND / 2
    if (how === 'beside') {
      const head = s.y - 1.35 * u
      x = side < 0 ? mid - cheek - bw : mid + cheek
      y = clamp(head - bh / 2, roof, Math.max(roof, high - EDGE - bh))
      tip = clamp(head - y, 20, Math.max(20, bh - 20))
      // The button takes the other side; or the place below the bubble, if there is none.
      hand = (side < 0 ? room : mid - u - ROUND - EDGE) < 0 ? side : -side
      if (hand === side && !bubble.inert) by = Math.max(by, y + bh + 10)
    } else {
      x = clamp(s.x - bw * (side < 0 ? 0.7 : 0.3), EDGE, Math.max(EDGE, wide - EDGE - bw))
      // (Over its head this is where the bubble ends, see the style sheet: it may grow as it likes.)
      y = how === 'over' ? Math.max(top, roof + TIGHT) : floor
      most = how === 'over' ? y - roof : below
      tip = clamp(s.x - x, 24, Math.max(24, bw - 24))
    }
    const limit = most < ROOMY ? `${Math.max(48, Math.round(most - 62))}px` : ''
    if (words.style.maxHeight !== limit) words.style.maxHeight = limit
    const bx = hand > 0 ? mid + u : mid - u - ROUND
    const goal = [x - s.x, y - s.y, clamp(bx, EDGE, wide - EDGE - ROUND) - s.x, clamp(by, EDGE, high - EDGE - ROUND) - s.y]
    const now = performance.now(), k = calm.matches ? 1 : 1 - Math.exp(-Math.min(now - then, 50) / 70)
    then = now
    // (What has only just come is there at once.)
    at = at ? at.map((v, i) => Math.abs(goal[i] - v) < 0.6 ? goal[i] : v + (goal[i] - v) * k) : goal
    // (It grows wider faster than it moves: never out of the window.)
    at[0] = clamp(at[0], EDGE - s.x, Math.max(EDGE, wide - EDGE - bw) - s.x)
    const px = (a, b) => `translate3d(${Math.round(a)}px, ${Math.round(b)}px, 0)`
    set(bubble, px(s.x + at[0], s.y + at[1]) + (how === 'over' ? ' translateY(-100%)' : ''))
    set(button, px(s.x + at[2], s.y + at[3]))
    hang(how === 'beside' ? side < 0 ? 'left' : 'right' : how)
    const point = `${Math.round(tip)}px`
    if (bubble.style.getPropertyValue('--gaga-aide-tip') !== point) bubble.style.setProperty('--gaga-aide-tip', point)
    // The duck may be breathing ten times a second only.
    if (at.some((v, i) => v !== goal[i])) later()
  }
  const deaf = duck.on('step', place)

  // ---- hands ----
  button.addEventListener('click', () => open('button'))
  nod.addEventListener('click', e => { e.stopPropagation(); open('ask') })
  bubble.addEventListener('click', e => {
    // (Somebody who marks words wants to have them, and not to talk.)
    const marked = window.getSelection()
    if (e.target.closest('a') || marked && !marked.isCollapsed && bubble.contains(marked.anchorNode)) return
    open('bubble')
  })
  words.addEventListener('keydown', e => { if (e.key === 'Enter' && e.target === words) open('bubble') })
  words.addEventListener('scroll', rolled, { passive: true })
  bubble.addEventListener('pointerenter', () => { hovers = true })
  for (const what of ['pointerleave', 'pointercancel']) bubble.addEventListener(what, () => { hovers = false; moved = performance.now() })

  // ---- sizes ----
  const sizes = new ResizeObserver(all => {
    for (const { target } of all) {
      if (target === stage) [wide, high] = [stage.clientWidth, stage.clientHeight]
      else [bw, bh] = [bubble.offsetWidth, bubble.offsetHeight]
    }
    later()
  })
  sizes.observe(stage)
  sizes.observe(bubble)
  // Where the page has been scrolled away from the duck nothing comes from that any more.
  const sight = new IntersectionObserver(all => {
    seen = all[all.length - 1].isIntersecting
    later()
  }, { rootMargin: '-60px 0px' })
  sight.observe(stage)
  // The same when it hides, leaves or falls over.
  const signs = new MutationObserver(later)
  signs.observe(stage, { attributes: true, attributeFilter: ['data-duck'] })

  bubble.inert = true
  stage.append(root)
  later()

  return {
    state,
    say,
    ask(words) {
      if (closed) return
      words = String(words ?? '')
      if (words === asks && name === 'waiting') return
      state('waiting')
      asks = words
      news(true)
    },
    clear() {
      if (closed) return
      ;[text, asks, over, shut] = ['', '', false, true]
      clearTimeout(timer)
      timer = 0
      later()
    },
    button(show) { button.hidden = !show },
    close() {
      if (closed) return
      closed = true
      cancelAnimationFrame(frame)
      clearTimeout(timer)
      deaf()
      for (const o of [sizes, sight, signs]) o.disconnect()
      root.remove()
      duck.aide('idle')
    },
  }
}
