// The duck's right-click menu, as the page shows it: beside the pointer for a mouse, up from the bottom for fingers.
// Its lines come out of the core (crates/core/src/menu.rs) every time it is opened.

const HEART = '<svg viewBox="0 0 20 18" aria-hidden="true"><path d="M10 17C4 12.6 1 9.6 1 5.9 1 3.2 3.1 1 5.7 1 7.5 1 9.1 2 10 3.6 10.9 2 12.5 1 14.3 1 16.9 1 19 3.2 19 5.9c0 3.7-3 6.7-9 11.1Z"/></svg>'

const make = (tag, set = {}, ...inside) => {
  const e = document.createElement(tag)
  for (const [k, v] of Object.entries(set)) v === false || v == null ? 0 : e.setAttribute(k, v)
  e.append(...inside)
  return e
}

/// `chosen(id, on)`: a line that does something was taken, and has turned its clock on by so many minutes.
export function menus(duck, chosen) {
  const few = window.matchMedia('(max-width: 640px), (hover: none)')
  let box = null, shade = null, panels = [], opener = null, hover = 0, right = true, unread = false
  /// The line at which the mouse points, and where that was when it was last pressed.
  let under = null, pressed = {}

  const close = back => {
    if (!box) return
    clearTimeout(hover)
    const old = shade ? [box, shade] : [box]
    old.forEach(e => e.classList.add('leaving'))
    box.inert = true
    setTimeout(() => old.forEach(e => e.remove()), 220)
    box = shade = null
    panels = []
    duck.canvas.style.translate = ''
    duck.menuClosed()
    opener?.setAttribute('aria-expanded', 'false')
    if (back) opener?.focus({ preventScroll: true })
    opener = null
  }
  const cut = depth => { for (const p of panels.splice(depth + 1)) p.remove() }
  const rows = p => [...p.querySelectorAll('button')]
  /// The line that is marked at first in a submenu: the one that is chosen there, or else the first.
  const start = p => p.querySelector('[role="menuitemradio"][aria-checked="true"]') ?? p.querySelector('button:not(.back)')
  const first = item => item.items ? item.items.map(first).find(id => id) || 0 : item.id || 0
  const mark = p => rows(p).forEach(r => { if (r.hasAttribute('aria-haspopup')) r.setAttribute('aria-expanded', r === p.parentRow) })

  const take = (item, row, depth) => {
    if (item.items) return deeper(item, row, depth, true)
    const on = duck.command(item.id)
    if (!item.kind || item.kind === 'flip') {
      close(true)
      return chosen(item.id, on)
    }
    // Settings can be tried one after another.
    const now = new Map()
    const walk = items => items.forEach(i => i.items ? walk(i.items) : now.set(i.id, i.tick))
    walk(duck.menu())
    for (const r of box.querySelectorAll('[aria-checked]')) r.setAttribute('aria-checked', !!now.get(+r.dataset.id))
  }

  const row = (item, depth) => {
    if (!item.text) return make('hr')
    if (item.off) {
      const [, full, text] = item.text.match(/^([♥♡]*)\s*(.*)$/)
      const line = make('p', { class: 'note' }, text)
      if (full) {
        const hearts = make('span', { class: 'hearts' })
        hearts.innerHTML = [...full].map(h => h === '♥' ? HEART : HEART.replace('<svg', '<svg class="none"')).join('')
        line.prepend(hearts)
      }
      return line
    }
    const r = make('button', {
      type: 'button',
      role: item.kind ? `menuitem${item.kind === 'radio' ? 'radio' : 'checkbox'}` : 'menuitem',
      tabindex: -1,
      'data-id': item.id,
      'aria-checked': item.kind && String(!!item.tick),
      'aria-haspopup': item.items && 'menu',
      'aria-expanded': item.items && 'false',
    }, item.text)
    r.addEventListener('click', () => take(item, r, depth))
    // The duck reads along. (On a phone nobody has pointed at the first line: it is just there.)
    r.addEventListener('focus', () => { if (box && !unread) duck.over(first(item)) })
    if (!few.matches) for (const what of ['pointerenter', 'pointermove']) r.addEventListener(what, e => {
      // (A menu grows while it opens. Nobody has pointed at a line that goes by beneath a mouse that has kept still since it was pressed.)
      if (under === r || e.clientX === pressed.x && e.clientY === pressed.y) return
      under = r
      clearTimeout(hover)
      r.focus({ preventScroll: true })
      // Long enough to cross a neighbour on the way into the open submenu.
      hover = setTimeout(() => {
        if (panels[depth]?.parentRow === r) return
        cut(depth)
        panels[depth].parentRow = null
        mark(panels[depth])
        if (item.items) deeper(item, r, depth)
      }, 130)
    })
    r.addEventListener('pointerleave', () => { if (under === r) under = null })
    return r
  }

  const panel = (items, depth, label) => {
    const p = make('div', { class: 'panel', role: 'menu', 'aria-label': label, tabindex: -1 })
    p.append(...items.map(i => row(i, depth)))
    return p
  }

  /// On a telephone the menu comes up over the place where it stands. It reads along there as well, and that is to be seen: so it goes up
  /// with it, and looks at us over its edge.
  const lift = () => {
    const face = shade && duck.face()
    if (!face) return
    const up = Math.min(face.bottom + 4 - window.innerHeight + panels[panels.length - 1].offsetHeight, face.top - 8)
    duck.canvas.style.translate = `0 ${-Math.max(0, Math.round(up))}px`
  }

  /// Opens the submenu of a line.
  const deeper = (item, from, depth, focus) => {
    clearTimeout(hover)
    const p = panel(item.items, depth + 1, item.text)
    if (few.matches) {
      const back = make('button', { type: 'button', class: 'back', role: 'menuitem', tabindex: -1 }, item.text)
      back.addEventListener('click', () => shallower())
      p.prepend(back)
      p.classList.add('from-right')
      panels[depth].hidden = true
      panels[depth].parentRow = from
      panels.push(p)
      box.append(p)
      lift()
      return start(p)?.focus({ preventScroll: true })
    }
    cut(depth)
    panels[depth].parentRow = from
    mark(panels[depth])
    panels.push(p)
    box.append(p)
    seat(p, from.getBoundingClientRect(), panels.slice(0, depth + 1))
    if (focus) start(p)?.focus({ preventScroll: true })
  }
  /// Where a submenu goes: beside its line `r`, and on to the side where the last one went. It leaves the face free that reads along; for
  /// that it goes up or down, as far as its line still leads into it. And where there is no room for it on either side it lies above or
  /// below its line, over as little as possible of the menus it comes from.
  const seat = (p, r, from) => {
    const wide = p.offsetWidth, high = p.offsetHeight, face = duck.face(), mid = (r.top + r.bottom) / 2
    // (Not where they are to be seen: they may still be unfolding.)
    const rest = from.map(q => {
      const [left, top] = [q.style.left, q.style.top].map(parseFloat)
      return { left, top, right: left + q.offsetWidth, bottom: top + q.offsetHeight }
    })
    let best = { cost: Infinity }
    for (const side of [right, !right]) {
      const at = side ? r.right + 2 : r.left - wide - 2
      for (const to of [r.top - 8, face && face.bottom + 4, face && face.top - high - 4, r.bottom + 2, r.top - high - 2]) {
        if (to === null) continue
        const [x, y] = fit(p, at, to)
        if (x === at && (y > mid - 6 || y + high < mid + 6)) continue
        const over = b => Math.max(0, Math.min(x + wide, b.right) - Math.max(x, b.left)) * Math.max(0, Math.min(y + high, b.bottom) - Math.max(y, b.top))
        const cost = rest.reduce((n, b) => n + over(b), (face ? 4 * over(face) : 0) + 3 * over(r)) + 12 * Math.abs(y - r.top + 8) + (side === right ? 0 : 1500)
        if (cost < best.cost) best = { cost, x, y, side }
      }
    }
    right = best.side
    place(p, best.x, best.y)
    p.style.transformOrigin = `${right ? 0 : 100}% ${Math.max(0, Math.min(high, mid - best.y))}px`
  }
  const shallower = () => {
    if (panels.length < 2) return close(true)
    panels.pop().remove()
    const p = panels[panels.length - 1], from = p.parentRow
    p.hidden = false
    p.parentRow = null
    mark(p)
    lift()
    from.focus({ preventScroll: true })
  }
  /// As near to there as it is all in the window. (Its size without the growing that it begins with.)
  const fit = (p, x, y) => [Math.max(8, Math.min(x, window.innerWidth - p.offsetWidth - 8)), Math.max(8, Math.min(y, window.innerHeight - p.offsetHeight - 8))]
  const place = (p, x, y) => {
    const at = fit(p, x, y)
    ;[p.style.left, p.style.top] = at.map(v => v + 'px')
    return at
  }

  /// It reads along, and that is to be seen: a menu that would cover its face stands beside that instead, on the side where there is room for
  /// what opens behind it as well.
  const beside = (p, [x, y], face) => {
    right = true
    if (!face) return
    const wide = p.offsetWidth, high = p.offsetHeight
    const after = face.right + 4, before = face.left - wide - 4
    const fits = (at, n) => at === after ? after + n * wide + 8 < window.innerWidth : before - (n - 1) * wide > 8
    right = x + wide / 2 > (face.left + face.right) / 2
    if (x > face.right || x + wide < face.left || y > face.bottom || y + high < face.top) return
    const at = [[after, 2], [before, 2], [after, 1], [before, 1]].find(([at, n]) => fits(at, n))?.[0]
    if (at === undefined) return
    right = at === after
    place(p, at, y)
  }

  const open = ({ x, y, from = null, keys = false }) => {
    close()
    const items = duck.menu()
    if (!items.length) return
    opener = from
    opener?.setAttribute('aria-expanded', 'true')
    box = make('div', { class: few.matches ? 'menu sheet' : 'menu', 'data-above': '' })
    const p = panel(items, 0, 'GAGA')
    panels = [p]
    box.append(p)
    document.body.append(box)
    if (few.matches) {
      box.addEventListener('click', e => { if (e.target === box) close(true) })
      // All the rest of the page is dark meanwhile, and the duck as well if it is not reading along.
      shade = make('div', { class: 'shade' })
      duck.canvas.parentNode[duck.face() ? 'before' : 'after'](shade)
      lift()
    } else {
      beside(p, place(p, x, y), duck.face())
    }
    // Without a line marked, but ready for the arrow keys: as menus do after a right click.
    unread = !keys
    if (keys || few.matches) rows(p)[0]?.focus({ preventScroll: true, focusVisible: keys })
    else p.focus({ preventScroll: true })
    unread = false
    box.addEventListener('keydown', press)
    box.addEventListener('contextmenu', e => e.preventDefault())
  }

  const press = e => {
    const p = panels[panels.length - 1]
    // (It is closing already, and still has the keyboard.)
    if (!p) return
    const all = rows(p), i = all.indexOf(document.activeElement)
    const go = j => all[(j + all.length) % all.length]?.focus({ preventScroll: false })
    const does = {
      ArrowDown: () => go(i + 1),
      ArrowUp: () => go(i < 0 ? -1 : i - 1),
      Home: () => go(0),
      End: () => go(-1),
      ArrowRight: () => { if (all[i]?.hasAttribute('aria-haspopup')) all[i].click() },
      ArrowLeft: () => { if (panels.length > 1) shallower() },
      Escape: shallower,
      Tab: () => close(true),
    }[e.key]
    if (!does) return
    e.preventDefault()
    e.stopPropagation()
    does()
  }

  // Anything that happens elsewhere puts it away, as people know it.
  const ending = new AbortController(), { signal } = ending
  document.addEventListener('pointerdown', e => {
    pressed = { x: e.clientX, y: e.clientY }
    if (box && !box.contains(e.target)) close()
  }, { capture: true, signal })
  document.addEventListener('keydown', e => { if (box && e.key === 'Escape') close(true) }, { signal })
  window.addEventListener('blur', () => close(), { signal })
  window.addEventListener('resize', () => close(), { signal })
  document.addEventListener('scroll', () => { if (!few.matches) close() }, { passive: true, signal })

  /// For good, before the duck is closed.
  const end = () => { close(); ending.abort() }

  return { open, close, end, get shown() { return !!box } }
}
