// How it grows up, to try. Fills <section id="ages"> of the page.

/// Until this is done nothing of it is to be seen.
export const READY = true
/// Its six little habits are there (grow/temper.rs); so is what comes once it is grown (grow/later.rs). Until then the page has no word about it.
const HABITS = true, LATER = true

/// Lines of its menu, see crates/core/src/menu.rs. NOW: what it really is.
const NOW = 104, HOME = 105, AHEAD = 212
/// What it is called; the line of the menu that turns it into that; how wide and high its picture is (200 pixels are one duck unit, so they stand
/// there as large as they are; tools/ages.py draws them and says so); what it says, one after the other; and what is funniest at that age: an
/// act by its name, or a line of the menu.
const AGES = [
  ['蛋', 0, 146, 176, ['还没到时候。', '有人。正忙着不出来。', '再敲，我就晚一天。', '我就是一只蛋。别问了。']],
  ['小毛球', 210, 242, 322, ['我不小。是网页太大。', '就长这么大，够用了。', '头上这个？是王冠。', '毛是借的，不还了。'], '跟它捉迷藏', 162],
  ['半大', 211, 302, 397, ['脚先到了，别的在路上。', '到顶了，不用再长。', '声音没劈，是分岔了。', '我看得见你头顶。'], '让它唱一首', 169],
  ['大鸭', NOW, 416, 448, ['我一直就这么大。', '最后一只，到我为止。', '小时候？没那回事。', '别比了，我赢了。'], '露一手', 'skill signs'],
  ['一年以后', AHEAD, 514, 443, ['多了个弟弟。别问。', '我才是最后一只。', '弟弟话少，随我。', '老？我这叫有年份。'], '翻它的小本子', 200],
]
/// What it may become, and how old accounts are settled: what stands on the button, and the act.
const WAYS = [['爱读书的', 'read'], ['有力气的', 'strong'], ['有派头的', 'grand'], ['爱吃的', 'eat'], ['爱蹦的', 'hop'], ['好捏的', 'soft']].map(([name, way]) => [name, `habit ${way}:3:aloud`])
const OLD = [['念账本', 'recall book'], ['看照片', 'recall photo']]
const GROWN = 3

/// `duck` is what gaga.js gives. The rest comes from page.js: a line of words, up to the duck and on, an act before their eyes, a line of
/// the menu, words onto the clipboard.
export const ages = (duck, { say, next, see, act }) => {
  const all = AGES.filter(a => LATER || a[1] !== AHEAD), at = document.querySelector('#ages'), $ = s => at.querySelector(s)
  const row = all => `<ul class="ways">${all.map(([name]) => `<li><button type="button">${name}</button></li>`).join('')}</ul>`
  at.setAttribute('aria-labelledby', 'ages-h')
  at.innerHTML = `
    <div class="title"><img src="img/age-1.webp" alt=""><span>长大</span></div>
    <h2 id="ages-h">它会长大</h2>
    <p class="lead">点一只，它就变成那只。<wbr>每只都说自己是最后一只。</p>
    <ol class="row" style="--sum: ${all.reduce((n, a) => n + a[2], 0)}; --gaps: ${all.length}">${all.map(([name, id, w, h]) => `
      <li><button type="button" aria-label="${name}，按下${id ? '变成它' : '敲一敲'}"><img src="img/age-${AGES.findIndex(a => a[0] === name)}.webp" width="${w}" height="${h}" style="--w: ${w}" alt="" loading="lazy"><span>${name}</span></button></li>`).join('')}
    </ol>
    <div class="told"><p aria-live="polite"></p><button type="button" class="does"></button><button type="button" class="now">回到现在</button></div>
    ${HABITS ? `<p class="how">你们常做什么，<wbr>它就长成什么样。</p>
    ${row(WAYS)}
    <p class="how">隔些天，<wbr>它还翻一笔旧账。</p>
    ${row(OLD)}` : ''}
    <p class="true">网页上这只一来就是大的。<wbr>想从小毛球养起，<wbr><a href="#how">下载桌面版</a>。</p>`
  const cards = [...at.querySelectorAll('.row li')], does = $('.does'), now = $('.now')
  /// Which of them it is, whether they still wait for that, and how often each has been heard. `press`: what was pressed last is what counts.
  let is = GROWN, waits = false, press = 0
  const heard = all.map(() => 0)
  const speaks = i => { $('.told p').textContent = `「${all[i][4][heard[i]++ % 4]}」` }
  const shows = i => {
    is = i
    cards.forEach((li, k) => k && li.querySelector('button').setAttribute('aria-pressed', k === i))
    does.textContent = all[i][5]
    now.hidden = i === GROWN
  }
  /// The picture hops; the egg rocks.
  const hops = li => {
    li.className = ''
    li.offsetWidth                               // so that it can begin again
    li.className = 'hops'
  }
  /// It turns into that before their eyes. Out of its bed, or out of a game, it comes first.
  const turns = async (i, li) => {
    const mine = ++press, was = is
    waits = true
    shows(i)
    speaks(i)
    let done = false
    await next(async () => {
      if (duck.state.away >= 0) return say(`它出门了。${duck.how()}。`, '它该到家了', () => act(HOME))
      if (!['idle', 'molt', 'slip', 'cap'].includes(duck.act) && !await see('idle')) return
      // (What comes in a year is not there while it is small, nor the other way round.)
      if (is !== GROWN && [is, was].some(k => all[k][1] === AHEAD)) duck.command(NOW)
      duck.command(all[i][1])
      done = true
    }, true, li)
    if (mine !== press) return
    waits = false
    if (!done) shows(duck.state.ahead ? was : GROWN)
  }
  cards.forEach((li, i) => li.querySelector('button').addEventListener('click', () => {
    hops(li)
    if (i) return turns(i, li)
    speaks(0)
    for (const delay of [0.05, 0.3]) duck.sound('Bonk', { pitch: 1.5, gain: 0.5, delay })
  }))
  now.addEventListener('click', () => {
    turns(GROWN, cards[GROWN])
    // (This button goes away now. Whoever has only keys goes on from the one that it is again.)
    cards[GROWN].querySelector('button').focus({ preventScroll: true })
  })
  does.addEventListener('click', () => {
    const what = all[is][6]
    next(() => typeof what === 'string' ? see(what) : act(what), true, does.parentNode)
  })
  at.querySelectorAll('.ways button').forEach((b, i) => b.addEventListener('click', () => next(() => see([...WAYS, ...OLD][i][1]), true, b.parentNode)))
  // They may have turned its clock back anywhere else on the page.
  duck.on('step', s => { if (!waits && is !== GROWN && !s.ahead) { shows(GROWN); speaks(GROWN) } })
  shows(GROWN)
  speaks(GROWN)
}
