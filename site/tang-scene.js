// What stands round the ducks of the pond (tang.html): the sky of the hour, the board in the water, the weeds that come up when the line is
// cut, the first lessons, the number of the rope, and what is read out to people who do not see. It knows nothing of the server.

const $ = s => document.querySelector(s)
const root = document.documentElement

// ---- the sky, as on the first page ----
const sky = () => {
  const h = new Date().getHours()
  root.dataset.sky = h < 5 || h >= 20 ? 'night' : h < 8 ? 'dawn' : h < 17 ? 'day' : 'dusk'
  $('meta[name=theme-color]')?.setAttribute('content', getComputedStyle(root).getPropertyValue('--sky-1').trim())
}
sky()
setInterval(sky, 60000)
const still = matchMedia('(prefers-reduced-motion: reduce)')

// ---- the board ----
let shown
/// `now`: { words, small, does: [[text, onclick], …] }, the first button is the large one. Null: it goes under.
export const board = now => {
  const sign = $('#sign')
  if (now === shown) return
  shown = now
  sign.classList.remove('waits')
  sign.classList.toggle('sunk', !now)
  if (!now) return
  const [words, small, does] = sign.children
  words.textContent = now.words
  small.textContent = now.small ?? ''
  small.hidden = !now.small
  does.replaceChildren(...(now.does ?? []).map(([textContent, onclick]) => Object.assign(document.createElement('button'), { type: 'button', textContent, onclick })))
  if (now.read) news(now.words)
}
/// No clipboard would have it: people take it from here.
export const byHand = link => {
  const field = Object.assign(document.createElement('input'), { readOnly: true, value: link, ariaLabel: '池塘的链接' })
  field.onfocus = () => field.select()
  $('#sign div').replaceChildren(field)
}

export const weed = up => $('#weed').classList.toggle('up', up)

// ---- what is read out ----
let heard = 0
export const news = words => {
  clearTimeout(heard)
  heard = setTimeout(() => { $('#news').textContent = words }, 150)
}

// ---- one line above the water: a lesson, or for a while something else ----
const LESSONS = { walk: '点水面，它走过去。', pull: '按住谁的脸，拉。', come: '有人摇绳。点「快来跳」。', leap: '喊跳就点，点哪儿都行。' }
const learnt = new Set()
let lesson = '', told = '', until = 0
const line = () => {
  const words = told || (lesson && LESSONS[lesson]) || '', hint = $('#hint')
  if (hint.textContent !== words) hint.textContent = words
  hint.hidden = !words
}
export const say = words => {
  clearTimeout(until)
  told = words
  line()
  until = setTimeout(() => { told = ''; line() }, 3200)
}
/// `rope`: 'leap', it wants our own one to; 'come', it waits for us.
export const teaches = (on, rope) => {
  const next = !on ? '' : rope === 'leap' ? (learnt.has('leap') ? '' : 'leap') : rope && !learnt.has(rope) ? rope : learnt.has('walk') ? (learnt.has('pull') ? '' : 'pull') : 'walk'
  if (next === lesson) return
  lesson = next
  line()
}
export const learns = what => learnt.add(what)

// ---- the rope's number ----
let number = '', fell = false
/// `mine`: our own one is at it.
export const count = (words, trips, mine) => {
  if (words === number && trips === fell) return
  const b = $('#count')
  b.classList.toggle('other', !mine)
  b.classList.toggle('fell', trips)
  if (words !== number) {
    b.textContent = words
    if (words && !trips && !still.matches) b.animate({ transform: ['scale(1.45, .7)', 'scale(.92, 1.12)', 'none'] }, { duration: 260, easing: 'ease-out' })
  }
  [number, fell] = [words, trips]
}
