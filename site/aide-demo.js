// One duck, and a helper that only knows a few lines by heart (aide.html). Nothing here asks anybody anything.
import { gaga } from './gaga.js'
import { aide } from './aide.js'

const $ = s => document.querySelector(s)
const stage = $('.stage'), nav = $('nav'), news = $('.news')
const LINES = {
  writing: '明天上午十点有个会。\n下午空着，可以偷懒。\n\n（它说：偷懒这句是它加的。）',
  ask: '要把会改到下午三点吗？',
  end: '改好了，明天下午三点。\n\n顺手做了三件事：\n1. 会议室换成靠窗那间\n2. 跟大家都说了一声\n3. 上午给你空出来，睡个懒觉\n\n说明在这儿：https://example.com/help\n\n哼，不是特意帮你的。\n只是正好路过。',
}
let told = 0
const tell = text => {
  clearTimeout(told)
  news.textContent = text
  news.classList.add('up')
  told = setTimeout(() => news.classList.remove('up'), 2400)
}

const duck = await gaga(stage, {
  ground: () => nav.getBoundingClientRect().top + 3,
  zoom: () => Math.min(1.5, Math.max(0.9, window.innerHeight / 560), window.innerWidth / 300),
  x: window.innerWidth < 640 ? 0.5 : 0.6,
})
const FROM = { button: '点了小按钮：这里该打开对话。', bubble: '点了气泡：这里该打开对话。' }
/// Something waits for people to press the button in the bubble.
let nods = null
const helper = aide(duck, stage, {
  label: '和助手说话',
  open: from => {
    if (from !== 'ask') return tell(FROM[from])
    tell('就当你点头了。')
    nods?.()
  },
})
Object.assign(window, { gaga: duck, helper })                    // for the curious, and for the tools

/// What is going on. Whoever presses something else ends that.
let run = 0
const wait = (ms, mine) => new Promise((on, off) => setTimeout(() => mine === run ? on() : off('over'), ms))
const types = async (text, mine) => {
  for (let i = 1; i < text.length; i += 1 + (i % 3)) {
    helper.say(text.slice(0, i))
    await wait(50, mine)
  }
  helper.say(text, { done: true })
}
const all = async mine => {
  helper.state('thinking')
  await wait(2600, mine)
  helper.state('running', { tool: '翻日历' })
  await wait(2600, mine)
  helper.state('running', { tool: '找会议室' })
  await wait(2200, mine)
  helper.state('writing')
  await types(LINES.writing, mine)
  await wait(2200, mine)
  // (Whoever does not nod is taken to have done so after a while: this is only a show.)
  helper.ask(LINES.ask)
  await Promise.race([new Promise(on => { nods = on }), wait(6000, mine)])
  if (mine !== run) return
  helper.state('running', { tool: '改时间' })
  await wait(2400, mine)
  helper.state('writing')
  await types(LINES.end, mine)
  helper.state('ok')
}
const does = {
  all,
  idle: () => { helper.clear(); helper.state('idle') },
  running: () => helper.state('running', { tool: '翻日历' }),
  writing: mine => { helper.state('writing'); return types(LINES.writing, mine) },
  waiting: () => helper.ask(LINES.ask),
}
nav.addEventListener('click', e => {
  const what = e.target.closest('[data-do]')?.dataset.do
  if (!what) return
  if (what === 'dark') return e.target.setAttribute('aria-pressed', document.body.classList.toggle('dark'))
  const mine = ++run
  nods = null
  helper.clear()
  Promise.resolve(does[what] ? does[what](mine) : helper.state(what)).catch(() => {})
})
