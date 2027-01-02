// GAGA in a page: the same duck as the Windows program, run by the same code (gaga.wasm, from crates/web).
// `stage` is an element without content that lies over the page and plays its desktop. The duck stands in front of
// whatever is below and can be pinched, pulled, carried about, fed and played with; everything beside it can be
// clicked as if it were not there. What the page around it does with that is up to page.js.
//
//   const duck = await gaga(stage, { ground: () => px, roof: () => px, zoom: () => 1.2, x: 0.6, kept: text })
//   const off = duck.on('ask' | 'link' | 'menu' | 'cue' | 'say' | 'act' | 'pull' | 'game' | 'step', what => ...)
//   const kept = duck.close()                 nothing of it is left on the page
// How another page takes it in: docs/embed.md.

import { snap } from './snap.js'

const ASKS = [, 'hide', 'show', 'quit', 'help', 'save', 'keys', 'keys-back', 'copy', 'link']
/// What an assistant on the page may be at, by its number (crates/core/src/acts/aide.rs).
const AIDE = ['idle', 'thinking', 'running', 'writing', 'retry', 'waiting', 'ok', 'stopped', 'error']
/// The page's copy of w.state().
const STATE = ['hour', 'minute', 'ahead', 'bedtime', 'asleep', 'away', 'mood', 'volume', 'hidden', 'band', 'unit', 'x', 'y', 'held', 'plays', 'both', 'grips']
/// Pixels per duck unit that a middling phone still draws sixty times a second.
const CALM = 210
/// Whatever is marked like this lies above the duck.
const ABOVE = '[data-above]'
const BUTTONS = 'a, button, input, select, label, summary'

export async function gaga(stage, { program = fetch(new URL('gaga.wasm', import.meta.url)), ground = () => stage.clientHeight, roof = () => 0, zoom = () => 1, hangs = () => false, x: startX = 0.5, kept = '' } = {}) {
  const file = await program
  if (!file.ok) throw new Error(`gaga.wasm: ${file.status}`)
  const code = await (WebAssembly.compileStreaming ? WebAssembly.compileStreaming(file) : file.arrayBuffer().then(b => WebAssembly.compile(b)))
  let w = null, gone = true, memory = kept, falls = 0
  /// Closed for good. Everything that listens does so until this is over.
  let ended = false
  const ending = new AbortController(), { signal } = ending
  /// Does the heavy work beside the page.
  const nest = new Worker(new URL('nest.js', import.meta.url))
  let hatched = () => {}
  nest.onmessage = ({ data }) => data.memory ? hatched(data.memory) : sound.made(data)
  nest.onerror = () => hatched(null)
  nest.postMessage({ code })
  const sound = speaker(() => state.volume ?? 1, order => nest.postMessage(order))
  const now = () => {
    const d = new Date()
    return [d.getTime() / 1000, d.getHours(), d.getMinutes(), d.getMonth() + 1, d.getDate(), d.getDay()]
  }
  /// Lets the nest build a duck: the memory of a program that has just done so. Null if it could not.
  const hatch = seed => new Promise(ready => {
    hatched = ready
    nest.postMessage({ clock: now(), kept: memory, seed })
  })
  /// A new duck. (A program that has fallen over cannot go on: a new one picks up what the old one remembered.)
  const wake = async () => {
    const seed = Math.random() * 2 ** 32 >>> 0
    const [{ exports }, born] = await Promise.all([WebAssembly.instantiate(code, {}), hatch(seed)])
    if (ended) return
    if (born) {
      const more = born.byteLength - exports.memory.buffer.byteLength
      if (more > 0) exports.memory.grow(more / 65536)
      new Uint8Array(exports.memory.buffer).set(new Uint8Array(born))
    }
    w = {}
    for (const [name, f] of Object.entries(exports)) {
      w[name] = typeof f !== 'function' ? f : (...a) => {
        try {
          return f(...a)
        } catch (e) {
          if (!gone) {
            gone = true
            if (++falls < 4) again()
            else tell('ask', 'broken')
          }
          throw e
        }
      }
    }
    if (!born) {
      w.clock(...now())
      send(memory)
      w.start(seed)
    }
  }

  // ---- texts and numbers across the border ----
  const bytes = new TextEncoder(), letters = new TextDecoder()
  const send = text => {
    const b = bytes.encode(text), at = w.letter(b.length)
    new Uint8Array(w.memory.buffer, at, b.length).set(b)
  }
  /// Numbers at an address. The call that gives the address comes first: it may move the memory.
  const numbers = (Kind, at, n) => new Kind(w.memory.buffer, at, n)
  const read = at => {
    const [from, length] = numbers(Uint32Array, at, 2)
    return letters.decode(new Uint8Array(w.memory.buffer, from, length))
  }

  /// A sound to be played, as the program describes it (`Shell::tell` in crates/web).
  const told = at => {
    const [sound, speed, gain, pan, delay, special, ...shape] = numbers(Float32Array, at, 12)
    return { sound, speed, gain, pan, delay, special, shape }
  }

  /// `roof`: where its desktop begins, from the top of the stage. All that it says stays below that, and so does its home; only
  /// in somebody's hand it gets further up.
  const state = { roof: 0 }, ears = {}
  /// Returns what ends that again.
  const on = (what, f) => {
    (ears[what] ??= []).push(f)
    return () => { ears[what] = ears[what]?.filter(g => g !== f) }
  }
  const tell = (what, about) => ears[what]?.forEach(f => f(about))

  // ---- the picture ----
  const root = document.documentElement
  const canvas = document.createElement('canvas')
  canvas.className = 'duck'
  canvas.tabIndex = -1
  canvas.setAttribute('role', 'img')
  canvas.setAttribute('aria-label', 'GAGA')
  const ink = canvas.getContext('2d')
  // A finger that lands on this does not scroll the page. It lies under the duck and is about as big.
  const grip = document.createElement('div')
  grip.className = 'duck-grip'
  stage.append(grip, canvas)

  let fine = 1, finest = 1
  // The picture lies in the program's memory; `home` is where that was when it was last looked at. When the memory has
  // moved, Safari does not even let us ask the old picture whether it is still there.
  let picture = null, home = null, from = 0, size = '', corner = [0, 0]
  const show = () => {
    const [x, y, wide, high, px, l, t, r, b] = numbers(Int32Array, w.frame(), 9)
    let all = false
    if (size !== (size = `${wide} ${high} ${fine}`)) {
      all = true
      canvas.width = wide
      canvas.height = high
      canvas.style.width = wide / fine + 'px'
      canvas.style.height = high / fine + 'px'
    }
    const { buffer } = w.memory
    if (home !== buffer || from !== px || picture.width !== wide || picture.height !== high) {
      picture = new ImageData(new Uint8ClampedArray(buffer, px >>> 0, wide * high * 4), wide, high)
      home = buffer
      from = px
      all = true
    }
    // Only what has changed, if this canvas has seen the rest.
    if (all) ink.putImageData(picture, 0, 0)
    else if (r > l) ink.putImageData(picture, 0, 0, l, t, r - l, b - t)
    corner = [x, y]
    canvas.style.transform = `translate3d(${x / fine}px,${y / fine + state.roof}px,0)`
  }
  /// For the style sheet: is it to be seen?
  const mark = () => {
    if (ended) return
    const is = gone ? 'gone' : state.hidden ? 'hidden' : hush || document.fullscreenElement ? 'hush' : 'here'
    if (stage.dataset.duck !== is) stage.dataset.duck = is
    if (is !== 'here') root.classList.remove('on-duck')
  }
  const here = () => stage.dataset.duck === 'here'

  // ---- how big, how sharp ----
  const measure = sharpness => {
    const z = zoom()
    finest = Math.min(window.devicePixelRatio || 1, 2)
    fine = Math.min(sharpness ?? Math.max(1, CALM / (100 * z)), finest)
    // A pixel of ours that is a pixel of the screen looks best.
    if (finest - fine < 0.1) fine = finest
    state.roof = roof()
    w.desktop(stage.clientWidth, ground() - state.roof, fine, z)
    w.hangs(hangs() ? 1 : 0)
  }
  // As sharp as the screen allows if that leaves time to spare, coarser if it does not: half a frame is enough, for a duck
  // that hangs from a finger costs twice as much as one that stands. Not in its first seconds: until the browser has made
  // fast code of the program, everything takes three times as long.
  let costs = [], patience = 0, fair = 0
  const judge = cost => {
    costs.push(cost)
    if (costs.length < 16 || held) return
    if (performance.now() < fair) return costs = []
    const middle = costs.sort((a, b) => a - b)[costs.length >> 1]
    costs = []
    if (middle > 8.5 && fine > 1) {
      patience = 40
      measure(Math.max(1, fine * Math.max(0.6, Math.sqrt(6.5 / middle))))
    } else if (middle < 4 && fine < finest && patience-- <= 0) {
      measure(fine * 1.25)
    }
  }

  /// Who has pressed a card waits to see it: told when it begins, or that it will not come any more.
  let waits = null
  const settle = comes => {
    const tell = waits
    waits = null
    // Who has asked for it looks on now, also with a hand that keeps still.
    if (comes) touched = performance.now() + 1500
    tell?.(comes)
  }

  // ---- time ----
  const look = () => {
    const loud = state.volume
    numbers(Float64Array, w.state(), STATE.length).forEach((v, i) => { state[STATE[i]] = v })
    if (state.volume !== loud) sound.level()
    state.unit /= fine
    state.x /= fine
    state.y = state.y / fine + state.roof
    mark()
  }
  let last = performance.now(), drawn = 0, next = 0, timer = 0, awake = false
  let touched = last, typed = -1e9, hush = false, act = '', words = '', plays = 0, cared = 0
  const calm = window.matchMedia('(prefers-reduced-motion: reduce)')

  /// Lets it live up to this moment. What it does and wants comes out of here.
  const live = t => {
    w.clock(...now())
    w.world(Math.max(t - touched, 0) / 1000, t - typed < 2000 ? 1 : 0, hush || document.fullscreenElement ? 1 : 0)
    const n = w.tick(Math.min(Math.max(t - last, 0) / 1000, 0.25))
    last = t
    for (let i = 0; i < n; i++) {
      const cue = told(w.cue(i))
      if (!hush) sound.play(cue)
      tell('cue', cue)
    }
    look()
    for (let a; (a = w.ask());) ask(ASKS[a])
    const doing = read(w.doing()), says = read(w.words())
    if (doing !== act) tell('act', act = doing)
    if (says !== words) tell('say', words = says)
    if (state.plays !== plays) tell('game', !!(plays = state.plays))
    if (waits && !w.waits()) settle(state.away < 0 || null)
  }
  const step = now => {
    next = 0
    if (!awake || gone) return
    const pace = w.pace()
    if (pace && now - drawn < 1000 / pace - 6) return plan(pace)
    drawn = now
    const began = performance.now()
    live(now)
    // Whoever wants less motion is spared its breathing and looking about.
    if (here() && !(calm.matches && act === 'idle' && now - touched > 4000)) {
      show()
      if (pace >= 50) judge(performance.now() - began)
    }
    tell('step', state)
    if (!gone) plan(w.pace())
  }
  const plan = pace => {
    if (next || timer || !awake || gone) return
    if (pace >= 45) next = requestAnimationFrame(step)
    else timer = setTimeout(() => { timer = 0; next = requestAnimationFrame(step) }, pace ? 1000 / pace - 12 : 500)
  }
  /// People do something with it, on this page.
  const care = () => { cared = Date.now() / 1000 }
  /// Something happens: no waiting for the next breath.
  const hurry = () => {
    clearTimeout(timer)
    timer = 0
    if (!next && awake && !gone) next = requestAnimationFrame(step)
  }
  /// It only lives while somebody can see it.
  let seen = true
  const stir = () => {
    const yes = seen && !document.hidden
    if (yes === awake) return
    awake = yes
    if (awake) {
      // Somebody has just come back.
      last = touched = performance.now()
      hurry()
    } else {
      drop()
      sound.rest()
      cancelAnimationFrame(next)
      clearTimeout(timer)
      next = timer = 0
    }
  }

  // ---- what only the page can do for it ----
  const ask = what => {
    if (what === 'hide' || what === 'show') {
      w.hide(what === 'hide' ? 1 : 0)
      state.hidden = what === 'hide' ? 1 : 0
    }
    if (what === 'keys') canvas.focus({ preventScroll: true })
    if (what === 'keys-back') canvas.blur()
    if (what === 'save') memory = read(w.kept())
    if (what === 'quit') gone = true
    if (what === 'copy') {
      const [at, length] = numbers(Uint32Array, w.portrait(), 2)
      snap(new Uint8Array(w.memory.buffer, at, length).slice()).then(to => {
        if (gone) return
        w.copied(to)
        hurry()
      })
    }
    if (what === 'link') {
      const text = read(w.link())
      // (At once: a browser allows it only while people click.)
      ;(navigator.clipboard?.writeText(text) ?? Promise.reject()).then(() => true, () => false).then(done => {
        if (gone) return
        w.linked(done ? 1 : 0)
        hurry()
        tell('link', { text, done })
      })
    }
    mark()
    tell('ask', what)
  }

  // ---- mouse and fingers ----
  let held = null, letGo = -1e9, unfit = false
  const spot = e => {
    const b = stage.getBoundingClientRect()
    return [(e.clientX - b.left) * fine, (e.clientY - b.top - state.roof) * fine]
  }
  /// Below the ground, among the buttons on which it stands.
  const low = e => e.clientY - stage.getBoundingClientRect().top > ground() + 4
  /// It stands in front of everything on the page but this: what lies above it there, and those buttons. The tub for its bath comes nearer to
  /// us than the duck, and hangs over them for some seconds: whoever presses one of them still means that. A game keeps all that is around
  /// it. (But where the duck only runs after the mouse there is nothing to press. That comes over the cards on the way: whoever presses one
  /// there means that, or the sign on it that ends the game.)
  const above = e => {
    if (e.target.closest?.(ABOVE)) return true
    if (!e.target.closest?.(BUTTONS)) return false
    return state.grips ? act === 'catch' && e.pointerType === 'mouse' && blank(e) : low(e)
  }
  /// Nothing can be seen there of the duck, nor of what belongs to it. (Where a game takes presses as well it leaves a trace of colour that
  /// nobody sees. Asked of the program and not of the canvas: that would have to be fetched back first.)
  const blank = e => {
    const [x, y] = spot(e).map((v, i) => Math.floor(v) - corner[i]), { width, height } = canvas
    return x < 0 || y < 0 || x >= width || y >= height || new Uint8Array(w.memory.buffer)[(from >>> 0) + (y * width + x) * 4 + 3] < 8
  }
  /// The spot of the duck that is meant by a press here, or nothing. Fingers are thick, and a mouse is not.
  const aim = (e, finger) => {
    if (gone || !here() || above(e)) return null
    const [x, y] = spot(e)
    // Above its roof a press is meant for the page, whatever comes by there.
    if (y < 0) return null
    // (But a finger on a button means that, even close to the duck: nobody would get to press it as long as that stands there. And between
    // two buttons it does not reach up to the duck.)
    const thick = finger && !low(e) && !e.target.closest?.(BUTTONS) ? 16 : 0
    const [hit, tx, ty] = numbers(Float32Array, w.aim(x, y, thick * fine), 3)
    return hit ? { x, y, tx, ty } : null
  }
  const far = () => { if (!held && !gone) w.pointer(0, -1e5, -1e5) }
  const free = () => {
    held = null
    letGo = performance.now()
    root.classList.remove('holds-duck')
  }
  const drop = () => {
    if (!held) return
    free()
    if (!gone) w.pointer(3, 0, 0)
  }
  // In the capture phase: it stands in front of buttons and links, too.
  document.addEventListener('pointerdown', e => {
    if (held || e.button || e.ctrlKey) return
    const at = aim(e, e.pointerType !== 'mouse')
    if (!at || !w.pointer(1, at.tx, at.ty)) return
    held = { id: e.pointerId, x: at.x, y: at.y, dx: at.tx - at.x, dy: at.ty - at.y, far: 0 }
    care()
    try { stage.setPointerCapture(e.pointerId) } catch { /* the finger is gone already */ }
    root.classList.remove('on-duck')
    root.classList.add('holds-duck')
    e.preventDefault()
    e.stopPropagation()
    live(performance.now())
    hurry()
  }, { capture: true, signal })
  document.addEventListener('mousedown', e => { if (held) e.preventDefault() }, { capture: true, signal })
  document.addEventListener('pointermove', e => {
    if (gone || (held ? held.id !== e.pointerId : e.pointerType === 'touch')) return
    // (The button came up where nobody has told us.)
    if (held && e.pointerType === 'mouse' && !(e.buttons & 1)) return up(3)(e)
    const [x, y] = spot(e)
    w.pointer(0, x + (held?.dx ?? 0), y + (held?.dy ?? 0))
    if (held) held.far = Math.max(held.far, Math.hypot(x - held.x, y - held.y) / fine)
    if (!held) root.classList.toggle('on-duck', here() && w.cursor() === 1 && !above(e))
    const off = Math.hypot(x / fine - state.x, y / fine + state.roof - state.y) / state.unit
    if (held || off < 5) hurry()
    if (held || off < 3) sound.near()
  }, { passive: true, signal })
  /// A finger does not hover: after a while it is nowhere. Games go on where it was last, so it is nowhere when they are over:
  /// the duck keeps still for as long as it takes something to be close by.
  const lifted = () => setTimeout(() => { if (!gone && performance.now() - letGo > 2900) state.plays ? lifted() : far() }, 3000)
  const up = kind => e => {
    if (held?.id !== e.pointerId) return
    const [x, y] = spot(e), { dx, dy, far } = held
    free()
    if (gone) return
    // How far the hand has been that lets go now, in duck units. What it held is still doing what one does in a hand.
    tell('pull', far / state.unit)
    w.pointer(kind, x + dx, y + dy)
    live(letGo)
    if (unfit) fit()
    hurry()
    if (e.pointerType !== 'mouse') lifted()
  }
  document.addEventListener('pointerup', up(2), { signal })
  document.addEventListener('pointercancel', up(3), { signal })
  // (Some browsers take the mouse away from us as soon as any of its buttons comes up. If that was another one the hand is still there. Asked
  // for a pointer that has nothing pressed they give nothing back, and do not say so.)
  stage.addEventListener('lostpointercapture', e => {
    if (held?.id !== e.pointerId) return
    try { stage.setPointerCapture(e.pointerId) } catch { /* the finger is gone */ }
    if (!stage.hasPointerCapture(e.pointerId)) up(3)(e)
  }, { signal })
  root.addEventListener('mouseleave', far, { signal })
  // Something that it holds open for people: over that the wheel turns pages, and the page stays where it is. (Only while they do
  // something together the browser has to ask before it scrolls.)
  const roll = e => {
    if (gone || e.ctrlKey || !e.deltaY || e.target.closest?.(ABOVE)) return
    if (w.wheel(...spot(e), -e.deltaY / (e.deltaMode ? 3 : 100))) e.preventDefault()
  }
  let rolls = 0
  on('step', s => {
    if (rolls === s.both) return
    rolls = s.both
    document[rolls ? 'addEventListener' : 'removeEventListener']('wheel', roll, { passive: false, signal })
  })
  // A finger on the duck must not scroll the page away; a finger beside it must. (While the page still rolls from the
  // last push, nothing can be prevented.)
  document.addEventListener('touchstart', e => { if (e.cancelable && (held || aim(e.changedTouches[0], true))) e.preventDefault() }, { passive: false, signal })
  document.addEventListener('touchmove', e => { if (e.cancelable && held) e.preventDefault() }, { passive: false, signal })
  // Letting go of it over a button is not a click on the button.
  document.addEventListener('click', e => {
    if (e.detail && performance.now() - letGo < 60) {
      e.preventDefault()
      e.stopPropagation()
    }
  }, { capture: true, signal })
  document.addEventListener('contextmenu', e => {
    const finger = !!e.pointerType && e.pointerType !== 'mouse'
    if (held || (finger && aim(e, true))) return e.preventDefault()
    if (finger || !aim(e, false)) return
    e.preventDefault()
    tell('menu', { x: e.clientX, y: e.clientY })
  }, { signal })
  // The space bar belongs to the page, but for the moments when a game has a use for it. And what people have reached with the
  // keyboard, a button, a link, a text, keeps it even then. (A button that was clicked has the focus as well: that says nothing.)
  let walked = false, taken = false
  document.addEventListener('focusin', e => { walked = e.target !== canvas && e.target.matches(':focus-visible') }, { signal })
  document.addEventListener('focusout', () => { walked = false }, { signal })
  document.addEventListener('pointerdown', () => { walked &&= document.activeElement.matches('input, textarea, [contenteditable]') }, { capture: true, signal })
  document.addEventListener('keydown', e => {
    const bar = e.code === 'Space' && !(e.ctrlKey || e.altKey || e.metaKey)
    if (bar && !gone && !(walked && document.activeElement !== document.body) && w.space()) {
      taken = true
      e.preventDefault()
      if (e.repeat) return
      // The button that was clicked last would be framed now, as if the key had been meant for it.
      if (document.activeElement !== canvas) document.activeElement?.blur()
      care()
      w.pointer(4, 0, 0)
      live(performance.now())
      hurry()
    // What goes into a button or into its menu is not typed: that is how people without a mouse talk to it.
    } else if (!['Shift', 'Control', 'Alt', 'Meta', 'Tab'].includes(e.key) && !e.target.closest?.('button, a, [role="menu"]')) typed = performance.now()
  }, { capture: true, signal })
  // (Some browsers press a button only when the key comes up.)
  document.addEventListener('keyup', e => {
    if (taken && e.code === 'Space') {
      taken = false
      e.preventDefault()
    }
  }, { capture: true, signal })
  // On a telephone there is none to speak of, and nothing hovers. Whoever chooses a game with a key will play it with one.
  const fingers = window.matchMedia('(hover: none)')
  let keyed = false
  const hands = () => w.means(fingers.matches ? 1 : keyed ? 2 : 0)
  fingers.addEventListener('change', () => { if (!gone) hands() }, { signal })
  for (const what of ['keydown', 'pointerdown']) window.addEventListener(what, () => { keyed = what === 'keydown' }, { passive: true, capture: true, signal })
  for (const what of ['pointerdown', 'pointermove', 'keydown', 'wheel', 'touchstart', 'scroll']) {
    window.addEventListener(what, () => { touched = performance.now() }, { passive: true, capture: true, signal })
  }
  // As long as it plays all of them are held, not only the duck; but when it waits for people, or shows them how it went, they may
  // want to move the page. (Those who run after snacks need more room than those who skip.)
  if (window.matchMedia('(any-pointer: coarse)').matches) on('step', s => {
    const [gw, gh, high, round] = !s.grips ? [1.7, 2.1, 2.05, 45] : act === 'rope' ? [4.4, 3.9, 3.5, 0] : [8.6, 4.4, 4.2, 0], top = Math.max(s.roof, s.y - high * s.unit)
    grip.style.cssText = `width:${gw * s.unit}px;height:${s.y + (gh - high) * s.unit - top}px;border-radius:${round}%;display:${here() && s.away < 0 ? 'block' : 'none'};` +
      `transform:translate3d(${s.x - gw * s.unit / 2}px,${top}px,0)`
  })

  // ---- sound ----
  // Browsers let a page make noise once it has been touched: a mouse counts when it is pressed, a finger only when it
  // is lifted. So with a finger the very first squeeze is silent, and the first thing to be heard is the letting go.
  for (const what of ['pointerdown', 'pointerup', 'touchend', 'click', 'keydown']) {
    document.addEventListener(what, sound.unlock, { passive: true, capture: true, signal })
  }

  // ---- its life ----
  let made = null, throat = null, helps = 0
  const begin = (x = stage.clientWidth * startX, hidden = 0) => {
    measure()
    hands()
    if (made !== null) w.stuff(made)
    if (throat !== null) w.voice(throat)
    w.begin(x * fine, (ground() - state.roof) * fine)
    if (hidden) w.hide(1)
    // (What is played only once has been seen.)
    if (helps > 0 && helps < 6) w.aide?.(helps)
    gone = false
    last = performance.now()
    fair = last + 2500
    live(last)
    show()
  }
  /// `kept`: what the duck of another page remembers. This one takes that over in the place that people have given it here
  /// (it may be on a walk just now), and hidden if it was.
  const again = async kept => {
    if (ended) return
    const place = kept && !gone && state.away < 0 ? [read(w.kept()).match(/^x (.*)$/m)[1] / fine, state.hidden] : []
    if (kept) memory = kept
    gone = true
    settle(null)
    await wake()
    if (ended) return
    begin(...place)
    awake = false
    stir()
  }
  /// The room it has or its size has changed. Not in anybody's hands.
  const fit = () => {
    if (gone) return
    unfit = !!held
    if (unfit) return
    measure(fine)
    hurry()
  }
  const sizes = new ResizeObserver(fit)
  const sight = new IntersectionObserver(all => {
    seen = all[all.length - 1].isIntersecting
    stir()
  }, { rootMargin: '-60px 0px' })
  /// For good: nothing of it is left, neither on the page nor beside it. Returns what it remembers, for the next one (`kept`).
  const close = () => {
    if (ended) return memory
    // It is put down, and its clock stands still.
    seen = false
    stir()
    if (!gone) memory = read(w.kept())
    ended = gone = true
    settle(null)
    for (const o of [sizes, sight]) o.disconnect()
    ending.abort()
    for (const what in ears) delete ears[what]
    nest.terminate()
    hatched(null)
    sound.close()
    canvas.remove()
    grip.remove()
    delete stage.dataset.duck
    root.classList.remove('on-duck', 'holds-duck')
    // (Whoever still has the duck in hand does not hold its memory with it. It may have been closed out of its own step: that ends first.)
    queueMicrotask(() => { w = picture = home = null })
    return memory
  }
  try {
    await wake()
  } catch (e) {
    close()
    throw e
  }
  // (For some minutes after a new version has come, a browser may still have the program of the last one, which does not know that.)
  w.hatched?.()
  begin()
  ;(window.requestIdleCallback ?? (f => setTimeout(f, 300)))(() => {
    if (ended) return
    sound.open()
    sound.stock(Array.from({ length: w.sounds() }, (_, i) => w.stock(i)))
  })
  sizes.observe(stage)
  sight.observe(stage)
  document.addEventListener('visibilitychange', stir, { signal })
  document.addEventListener('fullscreenchange', hurry, { signal })
  stir()

  return {
    on,
    state,
    canvas,
    fit,
    /// It had left; now it is back. Or it has been cared for on another page, and lives on with that memory.
    again,
    close,
    get act() { return act },
    /// What it is saying.
    get words() { return words },
    get here() { return here() },
    get memory() { return gone ? memory : (memory = read(w.kept())) },
    /// When people last did something with it on this page, in seconds since 1970. 0: not yet.
    get cared() { return cared },
    /// It makes room: so many pixels to the right.
    aside(by) {
      if (gone || held) return
      w.aside(by * fine)
      hurry()
    },
    /// Chooses a line of the menu; the numbers are those of crates/core/src/menu.rs. Returns by how many minutes that has
    /// turned its clock on.
    command(id) {
      if (gone) return 0
      const minute = () => Math.floor((Date.now() / 1000 + state.ahead) / 60), before = minute()
      care()
      hands()
      w.command(id)
      if (waits && !w.waits()) settle(null)
      live(performance.now())
      hurry()
      return minute() - before
    },
    menu: () => gone ? [] : JSON.parse(read(w.menu())),
    /// Where its face is in the window while it just stands about: a menu beside that lets people see how it reads along.
    face() {
      const at = gone ? 0 : w.face()
      if (!at) return null
      const b = stage.getBoundingClientRect(), [x, y, wide, high] = numbers(Float32Array, at, 4).map(v => v / fine)
      return { left: b.left + x, top: b.top + y, right: b.left + x + wide, bottom: b.top + y + high }
    },
    /// Tell it which line of the open menu is marked, for one that opens others that of the first of them, 0 for none: it reads along.
    over(id) {
      if (gone) return
      w.marked(id)
      hurry()
    },
    /// Tell it when the menu is closed: a game that waited goes on.
    menuClosed() {
      if (gone) return
      w.menu_closed()
      hurry()
    },
    how: () => gone ? '' : read(w.how()),
    /// What stands behind the # of a link that people have opened. Comes back as 0: nothing in it for the duck, 1: somebody comes in, 2: its own
    /// slip has come back.
    mail(text) {
      if (gone) return 0
      care()
      send(text.slice(0, 4096))
      const what = w.mail()
      hurry()
      return what
    },
    /// The words it has just asked to have on the clipboard. They go there by themselves; `on('link', { text, done })` tells whether they have.
    link: () => gone ? '' : read(w.link()),
    /// They are there after all, for people have copied them in some other way.
    linked(done) {
      if (gone) return
      w.linked(done ? 1 : 0)
      hurry()
    },
    /// 0: nobody is here, 1: it has a guest, 2: that has just gone, and there is a slip for it. What the guest is called, and what stands on
    /// the slip: only ever words of the program.
    guest: () => gone ? 0 : w.guest(),
    who: () => gone ? '' : read(w.who()),
    note: () => gone ? '' : read(w.note()),
    /// An act by its name, like 'react beak', if it has nothing else to do.
    play(name) {
      if (gone) return false
      care()
      send(name)
      const yes = w.play()
      hurry()
      return !!yes
    },
    /// The same for people who want to see just that: whatever it is doing is over then, and out of its bed it gets up first.
    /// Comes to true when it begins; to false if it cannot, for it is not here or in a hand; to null if they have chosen
    /// something else before it could begin.
    perform(name) {
      settle(null)
      if (gone) return Promise.resolve(false)
      care()
      hands()
      send(name)
      if (!w.perform()) return Promise.resolve(false)
      hurry()
      return new Promise(comes => { waits = comes })
    },
    /// The game, or what they do together, is over, as if they had pressed its cross. Or it is one that they still wait for:
    /// then it does not begin.
    stop() {
      if (gone || !(state.plays || state.both || act === 'balk')) return
      care()
      w.stop()
      live(performance.now())
      hurry()
    },
    /// What an assistant on the page is at, and the duck acts that out: 'thinking', 'running', 'writing', 'retry' or 'waiting' until another
    /// one comes, 'ok', 'stopped' and 'error' once; anything else is 'idle'. False: it cannot just now, and goes on with that when it can.
    aide(name) {
      helps = name === 'preparing' ? 2 : Math.max(0, AIDE.indexOf(name))
      if (gone) return false
      const yes = w.aide?.(helps)
      hurry()
      return !!yes
    },
    /// Its mood jumps there, 0 to 100: to show what that looks like.
    feel(level) {
      if (gone) return
      care()
      w.feel(level)
      hurry()
    },
    /// What it is made of: 0 sticky rice, 1 jelly, 2 firm rubber.
    stuff(n) {
      made = n
      if (!gone) w.stuff(n)
    },
    /// Its voice: 0 a wild duck's, 1 a rounder one, 2 a small one's.
    voice(n) {
      throat = n
      nest.postMessage({ throat: n })
      if (!gone) w.voice(n)
      sound.anew()
    },
    /// Something fills the whole desktop: it makes itself scarce until that is over.
    hush(yes) {
      if (gone) return
      drop()
      hush = yes
      mark()
      hurry()
    },
    /// A sound by its name, like 'Quack'.
    sound(name, { pitch = 1, gain = 1, delay = 0, pull = 0.5 } = {}) {
      if (gone) return
      send(name)
      const at = w.sound(pitch, gain, delay, pull)
      if (at) sound.play(told(at))
    },
    /// Whatever is heard just now ends.
    still: () => sound.stop(),
  }
}

/// Plays the sounds. `make` orders one from the nest, which sends it to `made`: what is heard often lies ready; what is
/// long, or different every time (flesh, a tired voice), is made when it is needed. The speaker is opened ahead, because
/// that takes longer than a frame lasts, but stays silent until the page has been touched; and it is shut again when
/// nothing has been heard for a while: an open one keeps computers from falling asleep. When a hand comes near the duck
/// once more, it opens before that is there.
export function speaker(volume, make) {
  /// Of every sound: the takes that lie ready, and the number of the next one. No take is ever heard twice.
  const shelf = [], takes = []
  /// What the shelf still lacks; ordered one by one, so that what is needed at once never waits for more than one.
  const lacks = []
  let ctx = null, out = null, waiting = [], playing = [], quiet = 0, orders = 0, filling = false, plan = [], age = 0
  /// Whether it has ever been open: before the page has been touched it may not be.
  let heard = false
  /// What the page had said before about its noises (see `open`), and whether this has been put away for good.
  let session = null, ended = false
  /// So much of what sounds together is let through as it is; above, it bends softly and never reaches 1.
  const LOUD = 0.6, MOST = 4
  /// How a sound is made that is to lie ready: at its own pitch, for a middling pull, by a fresh voice.
  const PLAIN = [1, 0.5, 0, 0, 0, 0]
  const open = () => {
    if (ctx || ended || !window.AudioContext) return
    // Beside other people's music, not instead of it. On an iPhone this also means: as silent as its switch says.
    if (navigator.audioSession) [session, navigator.audioSession.type] = [navigator.audioSession.type, 'ambient']
    ctx = new AudioContext({ latencyHint: 'interactive' })
    out = ctx.createGain()
    const bend = ctx.createWaveShaper(), rest = 0.98 - LOUD
    bend.curve = Float32Array.from({ length: 1025 }, (_, i) => {
      const x = (i / 512 - 1) * MOST, a = Math.abs(x)
      return a < LOUD ? x : Math.sign(x) * (LOUD + rest * Math.tanh((a - LOUD) / rest))
    })
    out.connect(bend).connect(ctx.destination)
    out.gain.value = volume() / MOST
    ctx.addEventListener('statechange', flush)
    // Some browsers would let it run from the start.
    ctx.suspend()
  }
  /// Opens it; and shuts it when nothing has been heard for so many seconds.
  const wake = (secs = 15) => {
    clearTimeout(quiet)
    quiet = setTimeout(() => ctx.suspend(), secs * 1000)
    if (ctx.state !== 'running') ctx.resume().then(flush, () => {})
  }
  const ask = (sound, shape, order) => {
    const take = takes[sound] ?? 0
    takes[sound] = take + 1
    make({ sound, take, shape, order, age })
  }
  const fill = () => {
    if (filling || !lacks.length) return
    filling = true
    ask(lacks.shift(), PLAIN, 0)
  }
  /// Fades out so quickly that it is no click.
  const end = (v, at = ctx.currentTime) => {
    v.loud.gain.setTargetAtTime(0, at, 0.012)
    v.source.stop(at + 0.08)
    v.to = at
  }
  const start = ({ sound, sample, speed, gain, pan, delay, at }) => {
    // What was ordered has already used up some of its delay.
    const from = ctx.currentTime + Math.max(0, delay - (performance.now() - at) / 1000), to = from + sample.duration / speed
    // Who pinches ten times in a row piles them up: then the oldest makes room.
    const beside = playing.filter(v => v.from < to && v.to > from), same = beside.filter(v => v.sound === sound)
    if (same.length > 2) end(same[0], from)
    else if (beside.length > 9) end(beside[0], from)
    const source = ctx.createBufferSource(), loud = ctx.createGain(), v = { sound, source, loud, from, to }
    source.buffer = sample
    source.playbackRate.value = speed
    loud.gain.value = gain
    let tail = source.connect(loud)
    if (pan && ctx.createStereoPanner) {
      const side = ctx.createStereoPanner()
      side.pan.value = pan
      tail = tail.connect(side)
    }
    tail.connect(out)
    source.onended = () => { playing = playing.filter(p => p !== v) }
    source.start(from)
    playing.push(v)
  }
  const flush = () => {
    if (ctx?.state !== 'running') return
    heard = true
    // What has just been ordered may still come in time; what should have been heard long ago is not made up for.
    const now = performance.now(), all = waiting.filter(c => now - c.at < 300 + c.delay * 1000)
    waiting = all.filter(c => !c.sample)
    for (const c of all) if (c.sample) start(c)
  }
  return {
    open,
    /// So many takes of every sound should lie ready.
    stock(all) {
      plan = all
      for (let n = 1; n <= Math.max(...plan); n++) plan.forEach((many, sound) => { if (many >= n) lacks.push(sound) })
      fill()
    },
    /// It has another voice: what lies ready is of no use any more.
    anew() {
      age++
      shelf.length = lacks.length = 0
      if (plan.length) this.stock(plan)
    },
    made({ sound, samples, rate, order, age: then }) {
      if (!window.AudioBuffer) return
      const sample = new AudioBuffer({ length: samples.length, sampleRate: rate })
      sample.copyToChannel(samples, 0)
      if (order) {
        const c = waiting.find(c => c.order === order)
        if (c) c.sample = sample
        flush()
      } else {
        if (then === age) (shelf[sound] ??= []).push(sample)
        filling = false
        fill()
      }
    },
    unlock() {
      open()
      if (ctx) wake()
    },
    /// Somebody's hand comes near.
    near() { if (heard && volume() > 0) wake() },
    play(cue) {
      if (!ctx || volume() <= 0) return
      const c = { ...cue, at: performance.now(), sample: cue.special ? null : shelf[cue.sound]?.shift() }
      waiting = [...waiting.slice(-40), c]
      if (c.sample) {
        lacks.push(c.sound)
        fill()
      } else ask(c.sound, c.shape, c.order = ++orders)
      wake(15 + cue.delay)
      flush()
    },
    /// Louder, quieter, silent: also what is heard just now.
    level() { out?.gain.setTargetAtTime(volume() / MOST, ctx.currentTime, 0.012) },
    /// Everything ends, also what was only to begin.
    stop() {
      waiting = []
      for (const v of playing) end(v)
    },
    /// Nobody looks any more.
    rest() {
      waiting = []
      for (const v of playing.splice(0)) v.source.stop()
      if (ctx?.state === 'running') ctx.suspend()
    },
    /// Put away for good.
    close() {
      this.rest()
      ended = true
      clearTimeout(quiet)
      shelf.length = lacks.length = 0
      ctx?.close()
      if (session) navigator.audioSession.type = session
      ctx = out = null
    },
  }
}
