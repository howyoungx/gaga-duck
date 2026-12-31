// Its door plate, guests, links for friends. Fills <section id="town"> of the page; and plays what stands behind
// the # of a link that people have opened: somebody comes in, or its own slip has come back.

/// Until this is done nothing of it is to be seen, and what stands behind the # of the address is left alone.
export const READY = true

/// Numbers of the menu, see crates/core/src/menu.rs.
const DO = { home: 105, plate: 500, name: 501, knock: 502, bye: 503, send: 504, reply: 505 }

/// What is on the page, without a line of HTML: words go in as words.
const make = (tag, more = {}, ...inside) => {
  const e = Object.assign(document.createElement(tag), more)
  e.append(...inside)
  return e
}
const button = (text, onclick, more) => make('button', { type: 'button', textContent: text, onclick, ...more })
/// Does this come true within so many seconds?
const until = async (is, secs) => {
  const since = performance.now()
  while (!is() && performance.now() - since < secs * 1000) await new Promise(requestAnimationFrame)
  return is()
}

/// The same as in ages.js. Names and slips come from `duck.who()` and `duck.note()` only, and go into the page as text, never as HTML.
export const town = (duck, { say, next, act }) => {
  // ---- who is here, and the slip ----
  // (Both lie above the duck, as `data-above` tells gaga.js: a press there is not for that.)
  const bar = make('div', { className: 'pond-bar', hidden: true }), slip = make('aside', { className: 'pond-slip', hidden: true })
  for (const e of [bar, slip]) e.dataset.above = ''
  bar.setAttribute('role', 'status')
  document.body.append(bar, slip)
  /// The words of the last link that somebody has come with, and those that lie on the slip for people to drag away.
  let came = '', held = ''
  const place = () => {
    const { x, y, unit } = duck.state, left = x - 1.5 * unit - 252, beside = left > 12
    slip.style.left = beside ? `${left}px` : `${(window.innerWidth - 240) / 2}px`
    // (It lies on the page and goes along with it: nobody has it before their eyes while they read on.)
    slip.style.top = `${window.scrollY + (beside ? Math.max(12, y - 2.1 * unit) : 58)}px`
  }
  window.addEventListener('resize', place)
  /// `link`: it can be taken by a corner and dragged to where people like.
  const lay = (title, note, link, ...more) => {
    held = link
    slip.draggable = !!link
    slip.classList.toggle('drags', !!link)
    slip.replaceChildren(button('×', () => { slip.hidden = true }, { className: 'x', ariaLabel: '收起纸条' }), make('b', { textContent: title }), make('p', { textContent: note }), ...more)
    place()
    slip.hidden = false
  }
  slip.addEventListener('dragstart', e => {
    if (!held) return
    e.dataTransfer.effectAllowed = 'copy'
    e.dataTransfer.setData('text/plain', held)
  })
  // (The one on the page has had it: it is for the other one.)
  const over = e => !slip.hidden && held && Math.hypot(e.clientX - duck.state.x, e.clientY - duck.state.y + duck.state.unit) < 1.3 * duck.state.unit
  document.addEventListener('dragover', e => { if (over(e)) e.preventDefault() })
  document.addEventListener('drop', e => {
    if (!over(e)) return
    e.preventDefault()
    say('这只看过了。拖给桌面上那只。')
  })
  const guests = () => {
    const is = duck.guest(), who = duck.who()
    if (is === 1 && who) {
      bar.replaceChildren(make('span', {}, make('b', { textContent: who }), ' 来串门了'), button('送客', () => duck.command(DO.bye)))
      slip.hidden = true
    } else if (is === 2 && !bar.hidden) {
      lay('回条', duck.note(), '', make('div', {}, button('抄回条', () => duck.command(DO.reply), { className: 'first' }), button('再来一次', () => { slip.hidden = true; open(came) })))
    }
    bar.hidden = is !== 1 || !who
  }
  // (Whatever needs room beside it gets that: the slip is there again afterwards.)
  const large = new Set(['guests', 'plate', 'notebook', 'visit', 'rope', 'catch', 'sleep', 'leave', 'away', 'back', 'skill', 'care',
    'bath', 'belly', 'bike', 'bowls', 'cake', 'gym', 'hide', 'photo', 'pump', 'read', 'school', 'sing', 'tug', 'work'])
  duck.on('act', a => {
    slip.classList.toggle('waits', large.has(a))
    guests()
  })

  // ---- links that people take with them ----
  duck.on('link', ({ text, done }) => {
    if (done) return say('抄好了，贴给朋友。')
    // The browser would not have it on its clipboard: then people take it from here.
    const words = make('textarea', { readOnly: true, value: text, rows: 3, ariaLabel: '链接', onfocus: () => words.select() })
    lay('自己抄一下', '这个浏览器不让它抄。', '', words, make('div', {}, button('抄走了', () => { slip.hidden = true; duck.linked(true) }, { className: 'first' })))
  })

  // ---- a link that people have opened ----
  let turn = 0
  const open = async text => {
    const me = ++turn
    let what = 0
    await next(async () => {
      // It may be out at its pond, or in bed.
      if (duck.state.away > 0) act(DO.home)
      if (!await until(() => duck.state.away < 0 && duck.act !== 'back', 25) || me !== turn) return
      what = duck.mail(text)
      if (what || me !== turn) return
      await duck.perform('idle')
      if (me === turn) what = duck.mail(text)
    }, false)
    if (what === 1) {
      came = text
      guests()
    }
    if (what !== 2) return
    const who = duck.who(), note = duck.note(), link = `${location.href.split(/[?#]/)[0]}#${text}`
    // First they see what it has brought.
    setTimeout(() => {
      if (me !== turn) return
      const mouse = window.matchMedia('(hover: hover) and (pointer: fine)').matches
      lay(`${who}写的回条`, note, mouse ? link : '', ...mouse ? [make('small', { textContent: '想让桌面上那只也收到，把这张纸条拖到它身上。' })] : [])
    }, 4200)
  }
  /// Whoever opens the page again is not to see it again: it goes out of the address at once. (Other words behind a # lead to a place on
  /// this page.)
  const look = () => {
    const text = location.hash.slice(1)
    if (!text.startsWith('v1.')) return
    history.replaceState(history.state, '', location.pathname + location.search)
    open(text)
  }
  window.addEventListener('hashchange', look)
  look()

  // ---- its part of the page ----
  /// The lines of the town that are in its menu now.
  const lines = () => {
    const all = items => items.flatMap(i => i.items ? all(i.items) : i.id ?? [])
    const found = new Set(all(duck.menu()).filter(id => id >= DO.plate && id < 510))
    duck.menuClosed()
    return found
  }
  const cards = [
    [DO.plate, '起个名字', '拨两下就好。它一个都不满意。', () => act(lines().has(DO.name) ? DO.name : DO.plate)],
    [DO.knock, '喊邻居来', '来了一只纸箱。它说没请。', () => act(DO.knock)],
    [DO.send, '叫它去串门', '抄条链接给朋友，点开它就到。', () => {
      // (At once, in this very click: later a browser would not let it.)
      if (lines().has(DO.send)) return duck.command(DO.send)
      act(DO.plate)
      say('先起个名字，再点一次。')
    }],
  ]
  const now = lines()
  const shown = cards.filter(([id]) => now.has(id) || id === DO.send && now.has(DO.plate))
  const picture = document.createElementNS('http://www.w3.org/2000/svg', 'svg'), use = document.createElementNS(picture.namespaceURI, 'use')
  picture.setAttribute('aria-hidden', 'true')
  use.setAttribute('href', '#i-day')
  picture.append(use)
  const section = document.getElementById('town')
  section.setAttribute('aria-labelledby', 'town-h')
  // (Nothing to press yet: then there is nothing to say either.)
  section.classList.toggle('bare', !shown.length)
  section.replaceChildren(
    make('div', { className: 'title' }, picture, make('span', { textContent: '芦苇塘' })),
    make('h2', { id: 'town-h' }, '它说不熟，', make('wbr'), '门牌已经挂好了。'),
    make('ul', {}, ...shown.map(([, name, about, does]) => make('li', {}, make('button', { type: 'button', onclick: does }, make('b', { textContent: name }), make('span', { textContent: about }))))),
    make('p', { className: 'lead', textContent: '名字和去过哪儿，都只在你自己的浏览器里。串门链接 # 后面那段，不会发给网站。' }),
    // (A page of its own: site/tang.html. The one thing here that talks to a server, and it says so.)
    make('a', { className: 'pond-door', href: 'tang' }, make('b', { textContent: '朋友池塘' }), make('span', { textContent: '发链接给朋友，点开就在同一片塘里。二十只，都说不熟。' })),
    make('p', { className: 'lead', textContent: '这一页要联网：塘号、长相和动作经过服务器，转给同一个塘的人。不用注册，不存资料。人走光，塘就没了。' }),
  )
}
