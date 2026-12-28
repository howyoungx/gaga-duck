// Three ways to feel and three voices, to be tried and compared. In place of the words on the first screen, and only with
// ?pick behind the address. What is chosen holds for this page until it is loaded again; the program is changed by hand
// (`Pet::new`: stuff; synth/recipe.rs: WHICH).

/// What there is, which of it the program has now, and what is said about each: on a phone, on its button, and otherwise below.
const ROWS = [
  ['手感', ['更糯', '果冻', '更紧'], 1, ['晃得慢', '不快不慢', '抖得快'], ['晃得慢，三两下就停', '不快不慢，多晃几下才停', '晃得快，抖好几下才停']],
  ['嗓子', ['野鸭', '圆润', '小鸭'], 0, ['像真鸭子', '像动画片', '奶声奶气'], ['沙沙的，最像真鸭子', '干净，像动画片里的', '又高又短，奶声奶气']],
]
const LOOK = `
.hello > .who, .pick { max-width: 520px }
.pick { display: grid; gap: 10px; margin-top: 12px }
.pick .row { display: grid; grid-template-columns: 2.6em 1fr; align-items: center; gap: 4px 10px }
.pick .row > b { font-size: 17px }
.pick .row > span { display: flex; gap: 8px }
.pick button { flex: 1 1 0; min-height: 44px; padding: 0 6px; border-radius: 99px; background: var(--bar-face); color: var(--bar-ink); font-weight: 900; font-size: 16px; white-space: nowrap }
.pick [aria-pressed="true"] { background: var(--orange); color: #fff8ec }
.pick i { grid-column: 2; font-style: normal; font-size: 14px }
.pick .last { display: flex; align-items: center; gap: 10px; font-size: 15px }
.pick .last button { flex: none; padding: 0 16px }
.pick small, .hello > .slim { display: none }
.hello > .who span { display: inline-block }
.coach { display: none }

/* On a phone all of it is one card with the duck below. Where that is higher than the window the first screen grows, and its
   stage with it. A little room is left between them, as far as there is any, for what the duck says; nothing of that lies over
   the card (roof, in page.js). */
@media (max-width: 899px) {
  .desk { height: auto; min-height: 100svh; grid-template-rows: auto auto minmax(190px, 1fr) auto }
  .stage { height: 100%; min-height: 0 }
  .doc, .pick i, .hello > .who { display: none }
  .hello { padding: 8px 0 clamp(6px, (100svh - 640px) * .4, 72px) }
  /* (A bed is higher than the duck. The card can be read and pressed all the same.) */
  .is-asleep .hello { position: relative; z-index: 7 }
  .hello > .slim { display: block; margin-top: 4px }
  h1 { font-size: min(10.2vw, 52px) }
  h1 > span { display: inline }
  h1 .soft i { margin-right: -.3em }
  .pick { padding: 12px 14px; border-radius: 22px; background: var(--paper); color: var(--ink); box-shadow: 0 18px 40px -22px #2b1b1099 }
  .pick button { min-height: 56px; border-radius: 18px; background: var(--cream); color: var(--ink); line-height: 1.3; transition: transform .5s var(--spring), background .2s }
  .pick button:active { transform: scale(1.04, .9); transition-duration: .06s }
  .pick small { display: block; font-size: 13px; font-weight: 500 }
  .pick .last { justify-content: space-between; font-size: 16px; line-height: 1.4 }
  .pick .last span span { display: inline-block }
  .pick .last button { min-height: 44px; padding: 0 20px; border-radius: 99px; background: var(--butter) }
}
/* Held sideways, it stands beside the card. */
@media (min-width: 560px) and (max-width: 899px) and (max-height: 539px) {
  .desk { grid-template-rows: auto auto 1fr auto }
  .hello { max-width: 52vw }
  h1 { font-size: 5.2vw }
}
`

/// Comes before the duck, so that nothing jumps when that is there. Returns what gives it the choices made by then.
export const pick = (hello, stage) => {
  const chosen = ROWS.map(r => r[2]), $ = (tag, ...inside) => { const e = document.createElement(tag); e.append(...inside); return e }
  const box = $('div'), last = $('p'), words = $('span'), copy = $('button', '复制')
  let duck = null
  box.className = 'pick'
  last.className = 'last'
  const line = () => [`手感要「${ROWS[0][1][chosen[0]]}」，`, `嗓子要「${ROWS[1][1][chosen[1]]}」。`]
  ROWS.forEach(([name, all, , short, notes], r) => {
    const row = $('div'), side = $('span'), note = $('i')
    row.className = 'row'
    row.setAttribute('role', 'group')
    row.setAttribute('aria-label', name)
    const show = () => {
      side.childNodes.forEach((b, n) => b.setAttribute('aria-pressed', n === chosen[r]))
      note.textContent = `${notes[chosen[r]]}。${r ? '捏它的嘴再听听。' : '拉它的脸，长短看着一样，松手才分得出。'}`
      words.replaceChildren(...line().map(part => $('span', part)))
      copy.textContent = '复制'
    }
    all.forEach((what, n) => {
      const b = $('button', what, $('small', short[n]))
      b.type = 'button'
      b.onclick = () => {
        chosen[r] = n
        show()
        if (!duck) return
        if (!r) return duck.stuff(n)
        duck.still()
        duck.voice(n)
        duck.sound('Quack', { delay: 0.05 })
        duck.sound('Gagaga', { delay: 0.6 })
      }
      side.append(b)
    })
    row.append($('b', name), side, note)
    box.append(row)
    show()
  })
  copy.type = 'button'
  copy.onclick = async () => {
    // (Inside another app a page may often not do that by itself. Then the words are marked, and it is done as in old times.)
    let done = await navigator.clipboard?.writeText(line().join('')).then(() => true, () => false)
    if (!done) {
      getSelection().selectAllChildren(words)
      done = document.execCommand('copy')
    }
    if (done) copy.textContent = '好了'
  }
  last.append(words, copy)
  box.append(last)
  hello.querySelectorAll('.who, .get').forEach(e => e.remove())
  // (Lines end where a sentence does.)
  const [wide, slim] = [['三种手感，三副嗓子，点一下就换。', '挑好了，最下面那句能复制。'], ['点一下就换，', '换完拉拉脸、捏捏嘴。', '手机别静音。', '挑好了，最下面那句能复制。']]
    .map(all => $('p', ...all.map(part => $('span', part))))
  wide.className = 'who'
  slim.className = 'who slim'
  hello.append(wide, slim, box)
  hello.parentNode.append(stage)
  document.head.append($('style', LOOK))
  return d => {
    duck = d
    if (chosen[0] !== ROWS[0][2]) duck.stuff(chosen[0])
    if (chosen[1] !== ROWS[1][2]) duck.voice(chosen[1])
  }
}
