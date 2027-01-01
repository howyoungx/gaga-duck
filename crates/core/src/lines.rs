//! What it says, and when. Short: a bubble holds about twelve characters a line, two lines at most.
//!
//! The voice: soft all over, only its beak is hard. It denies, and its body gives it away. Round, sure of itself, a
//! crooked reason for everything; funny because it means it, not because it shouts. The lower it feels, the less it
//! says. It speaks to "you", of itself and of what is in front of it; it never blames, begs, hurries or lectures, and
//! it saves its quacks. No two lines of one occasion play the same trick. What can be counted is tested at the end.
use crate::acts::sign::NEW_YEAR;
use crate::brain::Wish;
use crate::bubble::Bubble;
use crate::mood::Band;
use crate::util::{Bags, Now, Rng};

macro_rules! occasions {
    ($($(#[$m:meta])* $n:ident),* $(,)?) => {
        /// Occasions.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(u8)]
        pub enum Say { $($(#[$m])* $n),* }
        const NAMES: &[&str] = &[$(stringify!($n)),*];
        /// All of them.
        pub const ALL: &[Say] = &[$(Say::$n),*];
    };
}

occasions! {
    /// The program starts, or somebody comes back to the computer: by day, in the morning, in the evening.
    Hello, HelloMorning, HelloEvening,
    /// The program is started once more while it stands there.
    Here,
    /// It cannot write down what it wants to remember: there is no room on the disk; it is not allowed to. What it had
    /// written down cannot be read any more, and it has begun anew.
    DiskFull, Unwritten, Unreadable,
    /// Not seen for more than a day.
    LongTimeNoSee,
    /// Just out of the egg.
    Born,
    /// Once in its life each, and only if people have not found out by themselves: it can be pinched; pulled far enough
    /// it comes off the desktop; the right button opens its menu.
    HintPinch, HintLift, HintMenu,
    /// Once, on the third day: may it come by itself whenever the computer starts (the answer is a yes)? It may.
    AskAutostart, AutostartYes,
    /// Once at every turn of the year, when people write to each other: it has a board for that (the answer: it takes it out). Around
    /// new year's day, and around the lunar one: people do not say the same at both.
    AskYear, AskSpring,
    /// Its greeting on a day to count (see `days`; "%" is where the number goes, see `tell_days`).
    Days,
    /// Its greeting on a festival (see `festival`): new year's day; the day spring starts, though it is still cold; from
    /// the eve of the lunar new year to its third day; the dragon boats; the full moon of autumn.
    NewYear, SpringStarts, Spring, DragonBoat, MidAutumn,
    /// The last day of the year: the calendar has one page left, and it waits for midnight. Midnight.
    YearsEnd, Midnight,
    /// Hidden from the menu; the program ends.
    Hiding, Bye,
    /// Fingers let go of a part of it.
    PinchCheek, PinchBelly, PinchWing, PinchBeak, PinchFoot, PinchHead, PinchTail,
    /// Lifted by whatever it was held by; put down; thrown against the edge of the screen; stroked for long.
    Lifted, Landed, Bumped, Petted,
    /// Tapped up into the air again and again (acts/keepy.rs), down at last: many times; a few times.
    KeptUp, KeptDown,
    /// Pinched again and again and again.
    TooMuch,
    /// Behind the edge of the screen, with one eye out; found there: touched, it springs back.
    Peek, PeekFound,
    /// The pointer has not moved for half a minute, close beside it: it takes the mouse to be asleep.
    Pointer,
    /// Food: it would like some; that was good; its favourite; no room for more; it is not fed but looks at the food.
    Hungry, Yummy, Favourite, Full, Smells,
    /// Three mouthfuls or more within two minutes.
    Hiccup,
    /// Skipping: before the first jump; after so many jumps: 0 to 4, 5 to 14, 15 to 29, 30 to 49, 50 to 99, 100.
    RopeReady, RopeFew, RopeSome, RopeMany, RopeLots, RopeHot, RopeFull,
    /// One to three short of the record; as many as the record; a new record.
    RopeClose, RopeTie, RopeRecord,
    /// The game waits for people; the fifth game in a row; too sad to play; well, all right then.
    RopeWait, RopeTired, RopeNo, RopeYes,
    /// Catching: before; the rain of good things at the end; a hot pepper; bubble gum.
    CatchReady, CatchRain, CatchPepper, CatchGum,
    /// After fewer than 15; 15 to 29; 30 and more; a new record.
    CatchFew, CatchSome, CatchMany, CatchRecord,
    /// Asked to do something with them (acts/together/balk.rs). It lets them wait for a moment: it will not; it has not heard anything;
    /// it has run out of no; and then it does it, or it has counted to two, as its menu says. Or it is on its way already while it says
    /// that it will not, or for how much, or whose fault that is.
    Balk, Deaf, Deflates, Yields, Two, Mouth, Bargain, Feet,
    /// It has read along in its menu all the time, and now that is shut and nothing was chosen (reads.rs).
    Passed,
    /// Little contrary scenes of its days (acts/daily): its head has stayed at their hand; it has backed up until its bottom was there; it
    /// was not hungry, and has eaten that all the same; it has gone flat while they were away; it has not waited for them.
    Stuck, Backs, So, Melts, Waits,
    /// It hangs from the upper edge of the screen and is a lamp (acts/ceiling.rs; the last one: its cord has just been drawn for the first
    /// time); it lights up when it likes; drawn at too often it flickers; they have drawn it off; it has dropped off by itself.
    Ceiling, LampOwn, LampWild, LampDown, LampFell,
    /// It tells the hour (acts/daily/chime.rs), and that was once too often; once too few; it has lost count, and begun again; they have
    /// touched it meanwhile, and that was counted; twelve, and it is hungry; six, and it is off.
    ChimeMore, ChimeLess, ChimeAgain, ChimeTap, ChimeNoon, ChimeSix,
    /// Without having been asked: in high spirits; about this and that (many of them); something nice about people.
    Happy, Chat, Praise,
    /// In high spirits it has found something it likes, and gives it to people: any of props/souvenir.rs.
    Found,
    /// Quiet company: it sits on an egg, for a friend, as long as people asked for. It sits down; pinched meanwhile; time
    /// is up, the shell opens, and there is a grain of corn in it.
    Brood, Brooding, BroodDone,
    /// After ninety minutes without a break; the start and end of the week; at night, when people should be asleep.
    Rest, Monday, Friday, LateNight,
    /// It would like to play (the answer starts a game).
    Play,
    /// Feeling low; sad; no heart left (the answers of the last two make people sit with it).
    Lonely, Sad, Gloom,
    /// While somebody sits with it, once a minute at most; when they have sat long enough.
    Sitting, Rescued,
    /// Off to the pond: the answer keeps it here. It stays after all. Its bundle is on its back now.
    Leaving, Stay, Packing,
    /// On paper, not in a bubble: the letter it leaves (its last line, the hour of its return, is written by the
    /// program); the sign on the empty nest: just gone, over there, at night, nearly home.
    Note, Sign,
    /// Called while it is away (told like a story): just gone; called again too soon; on its way at night.
    NotHere, CallWait, CallNight,
    /// It answers from far away, from near by; here it comes.
    CallFar, CallNear, Comes,
    /// On paper: somebody ate from the plate; the lamp; a postcard; a line from its aunt, the goose.
    SnackGone, Lamp, Postcard, Aunt,
    /// Back again; what it brought (in the order of props/souvenir.rs); friends again; still a little sad, that day.
    Back, Gift, MadeUp, Moody,
    /// People were away from the computer for a while; a film or a talk in full screen has ended; called out of
    /// hiding; the clock on the wall has jumped.
    Returned, ShowOver, Unhide, ClockJump,
    /// Its diary, before it goes to bed: how often it was pinched today ("%" is where the number goes); not once. See
    /// `tell_diary`.
    Diary, DiaryNone,
    /// Its hour has come, but it holds up its board for the new year, and stays up until that is here.
    Watch,
    /// The bed: getting sleepy; good night; talking in its sleep; pinched while asleep; tucked in; the lamp switched
    /// off; the pointer may come under the quilt; woken by people; up in the morning.
    Sleepy, GoodNight, SleepTalk, NotNow, TuckedIn, LampOff, ComeIn, WakeUp, GoodMorning,
    /// Put to bed by day; the lamp switched on again; up in the morning after people were still there at two or three.
    Nap, LampOn, MorningAfter,
    /// Asleep, and carried off with its bed; when it has said something about that, a moment after that has been put down; and what it has to
    /// say in the morning, up where it has not fallen asleep.
    Hauled, Arrived, Elsewhere,
    /// The wooden sign: it holds one up that says people are away; one to be sent to somebody (the answer takes the
    /// picture); the one for the new year, and for the lunar one; people are back after some minutes (the answer puts it away);
    /// after a good while (`tell_held` puts the time where "%" is, in those that have one).
    SignUp, SignPose, SignYear, SignSpring, SignBack, Held,
    /// Its picture lies on the clipboard; in the downloads instead; nowhere.
    Copied, Saved, NotCopied,
}

/// The words, and what people may answer with a press on the button under them (nothing: no button).
pub type Line = (&'static str, &'static str);

pub fn lines(s: Say) -> &'static [Line] {
    match s {
        Say::Hello => &[
            ("到岗。岗位是圆。", "批准"),
            ("在呢。刚才也在。", "我知道"),
            ("嘎。这是「你好」的意思。", "嘎嘎"),
            ("你来之前，我排练了一下。", ""),
            ("你负责忙，我负责在。", ""),
            ("你一来，这里就满员了。", ""),
            ("我看了一圈，还是这里好。", ""),
            ("给你留了半边太阳。", ""),
            ("来啦？这块地我刚坐热。", ""),
        ],
        Say::DiskFull => &[
            ("电脑装满了，我的事记不下。", ""),
            ("盘满了。今天的事我先背着。", ""),
            ("嘎。盘上没空地了，腾一点？", ""),
            ("小本子塞不进去，盘是满的。", ""),
        ],
        Say::Unwritten => &[
            ("我的小本子写不进去了。", ""),
            ("字落不下去。今天的先记脑子里。", ""),
            ("嘎。存档存不进去，帮我看看？", ""),
            ("本子像是上了锁，写不进字。", ""),
        ],
        Say::Unreadable => &[
            ("旧本子坏了，前面的字读不出。", ""),
            ("以前记的读不出来了，重新记。", ""),
            ("嘎。旧本子花了，我换了本新的。", ""),
            ("本子坏了一本。你我还认得。", ""),
        ],
        Say::Here => &[
            ("在这儿呢。就一只，不多。", ""),
            ("我一直在，没挪窝。", ""),
            ("你点几下，也还是我一只。", "够了"),
            ("找我？圆的这个就是。", "找到了"),
            ("嘎。听见了，两下。", ""),
            ("喊我呀？我没走远，走了半步。", ""),
        ],
        Say::HelloMorning => &[
            ("早。今天还没拆封。", "一起拆"),
            ("早。头顶那撮毛还没起床。", "让它睡"),
            ("早。昨天的我托我问好。", ""),
            ("早上好。先借你一个哈欠。", ""),
            ("早。太阳也刚到，还没坐下。", ""),
            ("早。我比闹钟客气。", ""),
            ("早。先伸个脚……好了。", ""),
            ("早呀。嘴先醒的，嘎。", ""),
        ],
        Say::HelloEvening => &[
            ("晚上好。先圆为敬。", "敬你"),
            ("太阳下去了，换我值班。", "拜托了"),
            ("我是白的，算半盏灯。", ""),
            ("晚上好。今天剩下的归你。", ""),
            ("天黑了。别怕，有我，软的。", ""),
            ("晚上的我，比较好说话。", ""),
            ("不管忙没忙完，先坐。", ""),
        ],
        Say::LongTimeNoSee => &[
            ("你来了。我刚好也在。", "真巧"),
            ("你藏得真好，我认输。", "出来啦"),
            ("没等你，就是一直朝这边坐。", ""),
            ("想你？也就一根玉米那么多。", ""),
            ("你的位置，我趴着占的。", ""),
            ("要说的话排好队了，有点长。", ""),
            ("先捏我一下，看是不是你。", ""),
        ],
        Say::Born => &[
            ("看见你了。就你了。", "就我了"),
            ("我叫GAGA。你叫你。", "你好呀"),
            ("你好。里面有点挤。", ""),
            ("嘎？……哦，是我在叫。", ""),
            ("外面好大。还好有你。", ""),
            ("壳先别扔，我刚搬出来。", ""),
            ("你走慢点，我跟着呢。", ""),
        ],
        // It says these itself, and still people must know afterwards what to do with their hand.
        Say::HintPinch => &[
            ("捏我一下试试，别客气。", ""),
            ("按住脸拉一拉，弹坏算我的。", ""),
            ("我不建议捏脸。……很难停。", ""),
        ],
        Say::HintLift => &[
            ("拉远点，能把我拎走。", ""),
            ("抓着我往上拉，地会松手的。", ""),
            ("想让我搬家？捏住，往远处拉。", ""),
        ],
        Say::HintMenu => &[
            ("右键点我，有吃的。", ""),
            ("右键点我，有菜单。真有菜。", ""),
            ("右键点我，能翻我的抽屉。", ""),
        ],
        // Whoever says yes must know what to.
        Say::AskAutostart => &[
            ("以后你一开机，我就到。行吗？", "好呀"),
            ("开机的时候，顺便开一下我？", "好呀"),
        ],
        Say::AutostartYes => &[
            ("好。你开机，我开嘴。", ""),
            ("说好了，下次我先到。", ""),
            ("记住了。脚已经站好了。", ""),
            ("以后你的电脑，自带鸭子。", ""),
        ],
        // Whatever they answer, it takes its board out. (The button has the name that the menu gives to that.)
        Say::AskYear => &[
            ("新年好不用打字，我举着，你发。", "举个牌"),
            ("我有三个字，今天正好用。", "举个牌"),
            ("要跟谁说新年好？我的脸借你。", "举个牌"),
            ("群里要是缺张图，有我。", "举个牌"),
            ("我有块牌子，一年只用两回。", "举个牌"),
        ],
        Say::AskSpring => &[
            ("拜年不用跑腿，我举着，你发。", "举个牌"),
            ("要给谁拜年？脸我洗过了。", "举个牌"),
            ("七大姑八大姨，一张就够。", "举个牌"),
            ("牌子歇了一个月，又想上班。", "举个牌"),
        ],
        // These must be true of the seventh day and of the tenth year.
        Say::Days => &[
            ("第%天。圆满。", ""),
            ("%天前，我还是个蛋。", ""),
            ("今天是第%天，我没特意记。", "我也没"),
            ("脸借你%天了，不用还。", "那我留着"),
            ("我会数到%了，因为你。", ""),
            ("%天了，没有一天是方的。", ""),
            ("同桌%天，还是你最会捏。", ""),
        ],
        Say::NewYear => &[
            ("新的一年，一个脚印都没有。", "一起踩"),
            ("日历换了，鸭子没换。", ""),
            ("今年的第一个嘎，给你。", "收好了"),
            ("今天是一号。我也是。", ""),
            ("去年的圆，我带过来了。", ""),
            ("年是新的，你是原来的，正好。", ""),
        ],
        Say::SpringStarts => &[
            ("水暖了，我先知道。", ""),
            ("伸了一只脚，替你试过了。", ""),
            ("脚说春天到了，头还没收到。", ""),
            ("立春了。春立着，我坐着。", "我也坐着"),
            ("风软了，跟我学的。", ""),
            ("有根草先醒了，没吵别人。", ""),
            ("冬天还没走，它们在交班。", ""),
        ],
        Say::Spring => &[
            ("过年好。红包是圆的，是我。", ""),
            ("别家拜年，我给你拜个圆。", "同圆同圆"),
            ("福字贴倒了，我没敢扶。", ""),
            ("我不放炮，嘎两声，一样响。", ""),
            ("年怕红，怕响，还怕我。", ""),
            ("饺子像我。我确认过，不是。", ""),
            ("过年了，我把毛梳了两遍。", ""),
        ],
        Say::DragonBoat => &[
            ("龙船是加长的鸭子。我量过。", "原来如此"),
            ("他们划船，我就是船。", ""),
            ("咸的甜的别吵，我都张嘴。", ""),
            ("粽子穿得比我还厚。", ""),
            ("粽子有角，我替它圆一圆。", ""),
            ("鼓敲一下，肚子应一声。", ""),
            ("门上挂草，桌上挂我。", ""),
        ],
        Say::MidAutumn => &[
            ("今晚的月亮，学我学得真像。", "是挺像"),
            ("月亮圆一天，我圆一年。", ""),
            ("月饼圆，我也圆。先吃它。", "那先吃它"),
            ("馅的事别问我，我是实心的。", ""),
            ("兔子管上面，我管下面。", ""),
            ("隔得远没事，看的是同一个圆。", ""),
            ("月饼先别切，让我比一比。", ""),
        ],
        // The last quack of the year is for midnight, and the first of the next is a present (NewYear).
        Say::YearsEnd => &[
            ("日历只剩一页，我帮它按着。", "按稳了"),
            ("最后一页很薄，我没敢吹。", ""),
            ("我在等零点，它说在路上了。", ""),
            ("今年还剩一个嘎，留给零点。", ""),
            ("零点来了叫我，我就眯一下。", "我叫你"),
            ("今年还没走，我先送送它。", ""),
            ("我把今年翻了一遍，有你。", ""),
            ("说是明年见，其实就隔一觉。", ""),
        ],
        Say::Midnight => &[
            ("零点长得跟刚才一样。", ""),
            ("你好，新的一年。这是我朋友。", "你好呀"),
            ("零点进来了，没敲门。", ""),
            ("翻过去了。……好轻的一页。", ""),
            ("嘎！……这声算去年的。", ""),
            ("今年的第一眼，看的是你。", ""),
            ("十二点，我用脚趾数了两遍。", ""),
        ],
        // It has gone by the time they have read these: six characters at most. (The last two are for screens with a button in that
        // corner: see `tell_hiding`.)
        Say::Hiding => &[
            ("叫一声就来。", ""),
            ("躲好了，你数。", ""),
            ("收起来也圆。", ""),
            ("去桌面背面了。", ""),
            ("我在右下角。", ""),
            ("点右下角找我。", ""),
        ],
        Say::Bye => &[
            ("明天见，嘎。", ""),
            ("收工，明天见。", ""),
            ("脚印不用擦。", ""),
            ("叠好了，再见。", ""),
            ("左翅膀说再见。", ""),
            ("圆圆地走了。", ""),
        ],

        Say::PinchCheek => &[
            ("脸借你，记得还。", ""),
            ("弹回来了，一点没少。", ""),
            ("脸皮不厚，是有弹性。", ""),
            ("另一边听见了，它也要。", ""),
            ("年糕说它是跟我学的。", ""),
            ("脸红是你捏的，别多想。", ""),
            ("表情捏歪了，等我摆好。", ""),
            ("里面没有馅，我问过。", ""),
            ("再捏收玉米，一次一粒。", ""),
            ("没有很舒服。……一般舒服。", ""),
            ("刚才那么长的，也是我。", ""),
            ("捏了就算打过招呼了。", ""),
            ("手感是天生的，不用夸。", ""),
        ],
        Say::PinchBelly => &[
            ("里面是早饭，刚铺平。", ""),
            ("按一下弹三下，很划算。", ""),
            ("这不叫肚子，叫缓冲区。", ""),
            ("是肚子先笑的。", ""),
            ("再戳，嗝要插队了。", ""),
            ("存粮重地，轻拿轻放。", ""),
            ("软吧，我自己养的。", ""),
            ("上面能放一杯水，试过。", ""),
            ("自带游泳圈，不外借。", ""),
            ("手指会还你的，别急。", ""),
            ("有人在家，不用敲。", ""),
            ("这块我长得最认真。", ""),
            ("里面在开会，议题是玉米。", ""),
        ],
        // The wing is the pedal, the beak the horn, the tail the wheel. People find the car by themselves.
        Say::PinchWing => &[
            ("起飞失败，地太黏。", ""),
            ("你捏到油门了。", ""),
            ("送你一阵风，不用还。", ""),
            ("这对翅膀主要用来比划。", ""),
            ("机翼正常，乘客请坐好。", ""),
            ("小是小，但有两只。", ""),
            ("它俩平时没这么吵。", ""),
            ("扇两下，意思是你好你好。", ""),
            ("别拆，说明书我弄丢了。", ""),
            ("用完请折好，谢谢。", ""),
            ("我平时不用，怕吓到你。", ""),
            ("翅膀再长点，就能抱你了。", ""),
        ],
        Say::PinchBeak => &[
            ("嘎嘎！", ""),
            ("嘎？", ""),
            ("嘎。以上是我的发言。", ""),
            ("浑身都软，就这儿硬。", ""),
            ("别按喇叭，前面没车。", ""),
            ("唔……嘎！憋坏了。", ""),
            ("捏住也没用，我会腹语。", ""),
            ("我刚要说，你捏回去了。", ""),
            ("捏得住嘴，捏不住道理。", ""),
            ("嘴是扁的，话是圆的。", ""),
            ("叮咚。……不对，是嘎。", ""),
            ("会说嘎，不会写。", ""),
        ],
        Say::PinchFoot => &[
            ("这不是鞋，是原装的。", ""),
            ("痒！……再来一下也行。", ""),
            ("换一只，这只笑完了。", ""),
            ("脚蹼防滑，也防无聊。", ""),
            ("这是桨，上岸了才当脚。", ""),
            ("没有一双袜子配得上它。", ""),
            ("踩地板用的，你拿着也行。", ""),
            ("左边是啪，右边是嗒。", ""),
            ("我走路，脚会给我鼓掌。", ""),
            ("脚心没有心，只有痒。", ""),
            ("桌上的脚印，都是真迹。", ""),
            ("六个脚趾，你捏到第四个。", ""),
        ],
        Say::PinchHead => &[
            ("呆毛是天线，刚收到你。", ""),
            ("按一下，换个想法。", ""),
            ("脑袋很空，弹性才好。", ""),
            ("刚才想的事，弹走了。", ""),
            ("那撮毛是独居的，别惊动。", ""),
            ("揪它不会变聪明。……会吗？", ""),
            ("头顶是个问号，答案在肚子里。", ""),
            ("手放这儿吧，高度正好。", ""),
            ("找不到边吧，圆的。", ""),
            ("再揪，它就要开花了。", ""),
            ("到顶楼了，请抓好呆毛。", ""),
            ("那撮毛有想法，我没有。", ""),
        ],
        Say::PinchTail => &[
            ("尾巴不归你管，也不归我。", ""),
            ("谁？……哦，是你，没事。", ""),
            ("那是方向盘，我要拐弯了。", ""),
            ("就这一撮，省着点捏。", ""),
            ("回头找它，它又跑后面了。", ""),
            ("这里是背面，请走正门。", ""),
            ("屁股弹性好，是坐出来的。", ""),
            ("尾巴短，高兴起来不费事。", ""),
            ("从后面来的，都算偷袭。", ""),
            ("后背没长眼睛，长了尾巴。", ""),
            ("别小看它，它负责收尾。", ""),
            ("摇一下是好，摇两下是很好。", ""),
        ],
        // Lifted, its feet come last; put down, its head does.
        Say::Lifted => &[
            ("放我下来，我自己会掉。", ""),
            ("地好像矮了一点。", ""),
            ("我在飞。别说话。", ""),
            ("轻点晃，早饭还没坐稳。", ""),
            ("地拉着我不放，你劝劝它。", ""),
            ("等等，脚还没跟上。", ""),
            ("这个高度，看得见你。", ""),
            ("去哪儿都行，带上我就行。", ""),
            ("正在搬家，家具是我。", ""),
            ("拎着走，挺省脚。", ""),
        ],
        Say::Landed => &[
            ("稳。给自己打十分。", ""),
            ("检查过了，地是平的。", ""),
            ("就住这儿了。有窗。", ""),
            ("肚子跟地板打了个招呼。", ""),
            ("到站了。下车的只有我。", ""),
            ("着陆成功，没有观众受伤。", ""),
            ("到了。不用找零。", ""),
            ("落地无声。……嘎。", ""),
            ("脚到了，头马上到。", ""),
        ],
        Say::Bumped => &[
            ("碰壁了。还好我是软的。", ""),
            ("这堵墙，弹性不如我。", ""),
            ("到头了。我替你确认过。", ""),
            ("墙说它没事。我也没事。", ""),
            ("我没撞，是路用完了。", ""),
            ("弹回来的，还是原来那只。", ""),
        ],
        // It was no ball: it has been flying. Or it would have been, with better hands.
        Say::KeptUp => &[
            ("看见没，我自己会飞。", ""),
            ("不是你颠的，是我在跳。", ""),
            ("风托着我，你只是路过。", ""),
            ("刚才那叫散步，在天上。", ""),
            ("地太想我了，我才下来。", ""),
            ("手别酸，我还没飞够。", ""),
            ("我飞得慢，怕你跟不上。", ""),
            ("会飞这事，别往外说。", ""),
        ],
        Say::KeptDown => &[
            ("手真笨，我都飞慢了。", ""),
            ("你刚才颠的是空气吧？", ""),
            ("就这？我还没热身呢。", ""),
            ("下次点我，别点风景。", ""),
            ("连地板都接得比你准。", ""),
            ("是我太圆，手滑正常。", ""),
            ("再练练，我等得起。", ""),
        ],
        Say::Petted => &[
            ("毛防水，不防你。", ""),
            ("再揉一会儿就化了。", ""),
            ("没有蹭你，是头自己歪的。", ""),
            ("嗯，就是那儿，别换。", ""),
            ("你的手，比太阳近。", ""),
            ("停一下。……骗你的，别停。", ""),
            ("翅膀已经没力气反对了。", ""),
            ("那个咕噜声，是椅子。", ""),
            ("烦心事都被你摸平了。", ""),
            ("要是有两个我，也都归你。", ""),
            ("手先放着，刚捂热。", ""),
            ("再摸下去，我要说实话了。", ""),
        ],
        Say::TooMuch => &[
            ("等下，弹簧有点烫。", ""),
            ("再弹，要弹回昨天了。", ""),
            ("别动，我数数有几个你。", ""),
            ("脸先休息，肚子顶上。", ""),
            ("我没晕，是桌面在转。", ""),
            ("噗。……漏了点气，没事。", ""),
        ],
        Say::Peek => &[
            ("我没偷看，我光明正大地看。", ""),
            ("别看这边，这边没有鸭子。", "没看见"),
            ("我是窗帘。……窗帘不说话。", ""),
            ("这只眼上班，那只在休息。", ""),
            ("屏幕太小，我坐到外面来了。", ""),
            ("露一半，算半个位置。", ""),
            ("你接着忙，我就看看。", "看吧"),
        ],
        Say::PeekFound => &[
            ("你怎么知道那只眼是我的。", ""),
            ("刚才那只鸭子，跟我很像吧。", "很像"),
            ("下次我把这只眼也藏起来。", ""),
            ("轮到你躲了，我数。", "我躲好了"),
            ("被发现了。我藏得多好啊。", ""),
            ("好，现在是一整只了。", ""),
        ],
        Say::Pointer => &[
            ("嘘，鼠标睡着了。", ""),
            ("它今天跑了好多路。让它睡。", ""),
            ("要不要给它盖点什么。", "盖片羽毛"),
            ("它睡着了，还指着我。", ""),
            ("它没有眼皮，睡了看不出来。", ""),
            ("我小声点。……嘎。", ""),
            ("停在我旁边，算它有眼光。", ""),
        ],

        Say::Hungry => &[
            ("我的肚子说了句话，你听。", "开饭"),
            ("我有个朋友饿了，长得像我。", "请它吃"),
            ("嘴巴有点闲。", "塞点吃的"),
            ("闻到晚饭了，也可能是早饭。", "都来点"),
            ("碗很干净。干净得有点空。", "装满它"),
            ("这个点，好吃的应该醒了。", "端上来"),
            ("我只是路过你的右键。", "顺便吃点"),
            ("听说吃东西可以解饿。", "吃吃看"),
            ("肚子里有回声：喂——", "喂你"),
            ("我掐脚一算，该吃了。", "那就吃"),
            ("不急，我先把嘴张着。", "接着"),
            ("我在想一道题：玉米加玉米。", "等于饱"),
            ("有样东西在找我的嘴。", "给它带路"),
        ],
        Say::Yummy => &[
            ("这个第一好吃。", "上次也是"),
            ("第一名又换了，很公正。", ""),
            ("吧唧。……这是掌声。", ""),
            ("好吃得脚趾都张开了。", ""),
            ("它进肚子了，说谢谢你。", ""),
            ("一般。再来一口确认一下。", ""),
            ("你手里的，比碗里的香。", ""),
            ("嘎嘎香。", ""),
            ("想留一口给明天，没留住。", ""),
            ("掉了一粒，算请地板的。", ""),
            ("这口有点好吃，先别说话。", ""),
            ("嚼了三十下，舍不得咽。", ""),
            ("嘴里满了，先不嘴硬了。", ""),
        ],
        Say::Favourite => &[
            ("这个不用排名，它是评委。", ""),
            ("你怎么知道的。我没说过。", ""),
            ("我先抱一下，再吃。", ""),
            ("这个第一好吃。这次是真的。", ""),
            ("等等，我闭上眼再吃。", ""),
            ("尾巴先吃到了，你看它。", ""),
        ],
        // Six meals are inside: the seventh is pushed back.
        Say::Full => &[
            ("里面六位，第七位请稍等。", ""),
            ("它自己走回去的，不是我推的。", ""),
            ("从哪边看，我都一样了。", ""),
            ("弯不下腰了。……我有腰吗？", ""),
            ("装不下了，留一口给待会儿。", ""),
            ("心里还想吃，肚子不批。", ""),
            ("先放着，我看着它。", ""),
            ("谢谢你。这口先记账上。", ""),
            ("真的满了，你敲敲看。", ""),
            ("谢谢。连嗝都没地方站了。", ""),
        ],
        Say::Smells => &[
            ("我没看它，是它在看我。", ""),
            ("不用管我，我就闻闻。", ""),
            ("地上湿了一点，是期待。", ""),
            ("你拿稳，别让它掉我嘴里。", ""),
            ("脖子跟着它走的，不怪我。", ""),
            ("我可以等。它可以吗。", ""),
        ],
        Say::Hiccup => &[
            ("嗝。……谁？", "不是我"),
            ("嗝。……本来想说嘎的。", ""),
            ("嗝。里面在排座位。", ""),
            ("嗝。别数，数了它更来劲。", ""),
            ("我憋一下。……嗝。没憋住。", ""),
            ("嗝。刚才说到哪儿了。", ""),
        ],

        // The more jumps, the better it and the rope know each other.
        Say::RopeReady => &[
            ("我没说要跳，是脚说的。", ""),
            ("看我的，不许笑。", ""),
            ("脚准备好了，肚子还没。", ""),
            ("你说跳我就跳，才怪。", ""),
            ("先说好，绳子有脾气。", ""),
            ("热身做过了，在心里。", ""),
        ],
        Say::RopeFew => &[
            ("是绳子先动的手。", ""),
            ("绳子跟我还不太熟。", ""),
            ("刚才那下，是预告。", ""),
            ("摔得挺圆的。", ""),
            ("地上有点好看，我看看。", ""),
            ("我在教绳子绊人，它会了。", ""),
        ],
        Say::RopeSome => &[
            ("没数错吧？我觉得有一百。", ""),
            ("肚子多跳了两个，没算进去。", ""),
            ("绊的是左脚，右脚不服。", ""),
            ("我是故意停的，怕你数累了。", ""),
            ("刚学会，又忘了。", ""),
            ("前几个是跳的，后面是弹的。", ""),
        ],
        Say::RopeMany => &[
            ("绳子开始叫我老师了。", ""),
            ("别鼓掌。……鼓一下也行。", ""),
            ("有一下，我在天上想事情。", ""),
            ("这里面有三个是给你的。", ""),
            ("脚说它以前不知道自己会。", ""),
        ],
        Say::RopeLots => &[
            ("我没认真。……让我喘会儿。", ""),
            ("绳子想请假，我没批。", ""),
            ("落地太快，影子没跟上。", ""),
            ("这个数，麻烦再念一遍。", ""),
            ("小鸡看得忘了叽叽喳喳。", ""),
        ],
        Say::RopeHot => &[
            ("脚底冒烟了，闻到没。", ""),
            ("桌面都跳薄了一层。", ""),
            ("现在的我，一半是风。", ""),
            ("帮我看看，脚还在吗。", ""),
            ("小鸡说它俩想换个工作。", ""),
        ],
        Say::RopeFull => &[
            ("一百个！绳子服了。", ""),
            ("一百。后面的数我没学过。", ""),
            ("允许我大声一次：嘎！", ""),
            ("今天起，请叫我弹簧。", ""),
            ("跳完了。地还在，我看过。", ""),
        ],
        Say::RopeClose => &[
            ("就差一点，绳子抖了。", ""),
            ("纪录看了我一眼，跑了。", ""),
            ("闻到纪录的味道了。", ""),
            ("留一点，下次有得破。", ""),
            ("够着它了，没抓住，圆的。", ""),
        ],
        Say::RopeTie => &[
            ("平了。故意的。", ""),
            ("两个第一，正好一对。", ""),
            ("跟上次的我握了个手。", ""),
            ("一样多，说明我很稳定。", ""),
        ],
        Say::RopeRecord => &[
            ("破纪录了！嘎！", ""),
            ("上一个纪录，辛苦它了。", ""),
            ("头带我戴上了，红的那条。", ""),
            ("我和纪录，都没想到。", ""),
            ("这个数，我要讲给枕头听。", ""),
        ],
        // The catching game says these too: not a word of ropes.
        Say::RopeWait => &[
            ("我等你，不急。", ""),
            ("这姿势我保持，没问题。", ""),
            ("数羽毛呢，才数到九。", ""),
            ("中场休息，水果自备。", ""),
            ("暂停。连我的肚子都停了。", ""),
        ],
        Say::RopeTired => &[
            ("腿说它累，我没同意。", ""),
            ("让我坐着跳，行吗。", ""),
            ("我没喘，是肚子在拍手。", ""),
            ("绳子累了，我陪它歇歇。", ""),
            ("换你跳，我来数。", ""),
        ],
        // Two rubs on the belly change its mind.
        Say::RopeNo => &[
            ("今天不想跳……", ""),
            ("脚在，劲不在。", ""),
            ("绳子先放着，它不急。", ""),
            ("要不，先揉揉肚子。", ""),
            ("今天的我，有点贴地。", ""),
        ],
        Say::RopeYes => &[
            ("那就跳一小会儿。", ""),
            ("好吧，是肚子答应的。", ""),
            ("就三下。……五下也行。", ""),
            ("劲回来了，刚到。", ""),
        ],
        Say::Balk => &[
            ("不去。……我说完了。", ""),
            ("今天我负责不动。", ""),
            ("我的脚说它有约了。", ""),
            ("不。就一个字，没了。", ""),
        ],
        Say::Deaf => &[
            ("风好大，听不见。", ""),
            ("啦啦啦。谁在说话？", ""),
            ("刚才好像有人。没有吧。", ""),
            ("这片天，长得真天。", ""),
        ],
        Say::Deflates => &[
            ("气用完了。那走吧。", ""),
            ("鼓着也累，算了。", ""),
            ("漏了。……去就去。", ""),
            ("这口气，先欠着。", ""),
        ],
        Say::Bargain => &[
            ("就三秒。多的算送你。", ""),
            ("讲好了，就一小会儿。", ""),
            ("只来一半，另一半看心情。", ""),
            ("就这一次。下次另算。", ""),
        ],
        Say::Feet => &[
            ("我不想，是脚自己想的。", ""),
            ("是脚答应的，我没有。", ""),
            ("脚，你又替我做主。", ""),
            ("我反对。脚没听见。", ""),
        ],
        Say::Mouth => &[
            ("不去。……往哪边走？", ""),
            ("别误会，我只是路过。", ""),
            ("谁要去啊。……我到了。", ""),
            ("不行，除非现在就开始。", ""),
        ],
        Say::Stuck => &[
            ("头自己过去的。", ""),
            ("够了够了。", ""),
            ("在量脖子有多长。", ""),
            ("是风吹的。", ""),
        ],
        Say::Backs => &[
            ("倒车，请注意。", ""),
            ("路过你的手。", ""),
            ("尾巴先到的。", ""),
            ("倒着走，看得远。", ""),
        ],
        Say::So => &[
            ("也就那样。", ""),
            ("嘴自己开的。", ""),
            ("帮你尝一下。", ""),
            ("一般。再来一口。", ""),
        ],
        Say::Melts => &[
            ("我一直坐着的。", ""),
            ("刚才在练平。", ""),
            ("这不叫躺平，叫坐得低。", ""),
            ("地板有点想我。", ""),
        ],
        Say::Waits => &[
            ("没等，刚好朝这边。", ""),
            ("在看风景。", ""),
            ("尾巴痒，才摇的。", ""),
            ("我也刚回来。", ""),
        ],
        Say::ChimeMore => &[
            ("多的那声送你。", ""),
            ("最后那声是回音。", ""),
            ("没数错，是钟少了一下。", ""),
            ("多一声，算小费。", ""),
            ("凑个整，不用找。", ""),
            ("那声是练嗓子，不算。", ""),
        ],
        Say::ChimeLess => &[
            ("少的那声，我留着自己听。", ""),
            ("最后一声我嘎在心里。", ""),
            ("省着点嘎，晚上还要用。", ""),
            ("还差一声？你耳朵漏了。", ""),
            ("那声还在路上，先别等。", ""),
            ("打了个折，不谢。", ""),
        ],
        Say::ChimeAgain => &[
            ("重数的才准。钟不准。", ""),
            ("没忘，我给你留了个悬念。", ""),
            ("第一遍是彩排，不收钱。", ""),
            ("数字自己跑的，我追回来了。", ""),
            ("两遍都对，你挑一个。", ""),
        ],
        Say::ChimeTap => &[
            ("你戳的那下也算点数。", ""),
            ("几点了？问你的手指头。", ""),
            ("你一按，时间就快了。", ""),
            ("你加的，你负责过完。", ""),
            ("钟都没你会插嘴。", ""),
        ],
        Say::ChimeNoon => &[
            ("十二点太长，嘎饿了。", ""),
            ("嘎到第十三下，是肚子叫的。", ""),
            ("报完了。饭呢？", ""),
            ("中午嘎一次，要吃两顿补。", ""),
            ("谁定的十二下？一下就够。", ""),
        ],
        Say::ChimeSix => &[
            ("剩下两下，明天再报。", ""),
            ("下班！钟也下班！", ""),
            ("六点不嘎六下，这叫准点走。", ""),
            ("到点了，多一声算加班。", ""),
            ("铃我扔了，你也快收。", ""),
        ],
        Say::Ceiling => &[
            ("你倒过来了。", ""),
            ("今天我住楼上。", ""),
            ("血没倒流，毛倒流了。", ""),
            ("别拉。……拉都拉了。", ""),
        ],
        Say::LampOwn => &[
            ("开着呢。我自己开的。", ""),
            ("你拉你的，我亮我的。", ""),
            ("声控的。听我的声。", ""),
            ("省电模式，省你的。", ""),
        ],
        Say::LampWild => &[
            ("这灯不听话，像我。", ""),
            ("灯泡的错，不怪我。", ""),
            ("嗝。……没电了。", ""),
            ("拉这么勤，电费你出。", ""),
        ],
        Say::LampDown => &[
            ("天花板先松的手。", ""),
            ("顶灯改成落地灯了。", ""),
            ("是我自己要下来的。", ""),
            ("灯拆了，记得装回去。", ""),
        ],
        Say::LampFell => &[
            ("没掉。地自己上来的。", ""),
            ("我在试地板，合格。", ""),
            ("掉下来的是你。", ""),
            ("我睡到站了，下车。", ""),
        ],
        Say::Passed => &[
            ("没看，路过菜单。", ""),
            ("我不识字的，真的。", ""),
            ("眼睛自己过去的。", ""),
            ("刚才在数云，数到一。", ""),
            ("菜单？什么菜单。", ""),
        ],
        Say::Yields => &[
            ("去就去。是我自己要去的。", ""),
            ("行吧，脚已经出发了。", ""),
            ("就一下。不，两下。", ""),
            ("我刚好也想去，碰巧。", ""),
        ],
        Say::Two => &[
            ("二。", ""),
            ("二。没有三。", ""),
            ("一点九。……二。", ""),
            ("二。数得够慢了吧。", ""),
        ],
        Say::CatchReady => &[
            ("你往哪儿指，我往哪儿接。", ""),
            ("嘴已经张好了。", ""),
            ("今天的天气：零食。", ""),
            ("不用点，带着我跑就行。", ""),
            ("掉下来的，都算我的。", ""),
            ("小鸡捡地上的，我管天上。", ""),
        ],
        Say::CatchRain => &[
            ("不用伞！", ""),
            ("嘴不够用了！", ""),
            ("天漏了，漏得好。", ""),
            ("都别急，排队进来。", ""),
            ("下大了！别停！", ""),
        ],
        Say::CatchPepper => &[
            ("不辣。……嘎！", ""),
            ("我没喷火，我在照明。", ""),
            ("谁把夏天放进来了。", ""),
            ("水。水。水。", ""),
            ("快让开，我停不下来。", ""),
        ],
        Say::CatchGum => &[
            ("慢点，我第一次当气球。", ""),
            ("天上见。", ""),
            ("泡泡比我还圆，我服。", ""),
            ("先别戳，我还没看够。", ""),
            ("风，往零食那边吹。", ""),
        ],
        Say::CatchFew => &[
            ("我在让着小鸡。", ""),
            ("有几个是自己躲开的。", ""),
            ("少是少，每个都认识。", ""),
            ("嘴还在热身。", ""),
            ("地比我先张的嘴。", ""),
        ],
        Say::CatchSome => &[
            ("漏掉的那几个，我不认识。", ""),
            ("我接住一半，头接住一半。", ""),
            ("中间那段我在嚼，没空接。", ""),
            ("嘴和脚商量了一路，没说好。", ""),
            ("脖子拉长了，一会儿收回来。", ""),
            ("别问漏了几个，问好不好吃。", ""),
        ],
        Say::CatchMany => &[
            ("天上现在很干净。", ""),
            ("我的嘴，今天很有名。", ""),
            ("打个嗝，算鞠躬。", ""),
            ("小鸡没捡着，不好意思。", ""),
            ("它们是自己飞进来的。", ""),
        ],
        Say::CatchRecord => &[
            ("新纪录！还是热的！", ""),
            ("肚子写进历史了。", ""),
            ("旧纪录我吃掉了。", ""),
            ("这个数字，看着就饱。", ""),
            ("嘎！……嗝。都是真心的。", ""),
        ],

        Say::Happy => &[
            ("今天我晴，局部有玉米。", ""),
            ("高兴放哪儿好，先放你这儿。", "放好了"),
            ("我蹦了一下，没人看见。", "我看见了"),
            ("哼了首歌，只有一个音。", "好听"),
            ("嘴角？我没有嘴角。", ""),
            ("想转个圈，先通知你。", "准了"),
            ("嘎嘎。没事，就想嘎一下。", ""),
            ("脚自己在打拍子。", ""),
            ("好事不大，正好一口。", ""),
            ("现在很好，先别动它。", ""),
            ("今天的弹性，有十二成。", ""),
            ("尾巴摇它的，跟我没关系。", ""),
            ("我宣布，今天算个好日子。", "附议"),
        ],
        Say::Chat => &[
            // The desktop.
            ("你忙，我在旁边圆着。", "圆吧"),
            ("巡逻完毕，窗口都没跑。", ""),
            ("回收站我看过了，没有我。", "当然没有"),
            ("时间我盯着呢，它还是走了。", "不怪你"),
            ("那个圈一直转，它不晕吗。", ""),
            ("图标站了一天，没人喊稍息。", "稍息"),
            ("鼠标跑来跑去，在找什么。", "在找你"),
            ("关掉的窗口，都去哪儿了。", "回家了"),
            ("左上角和右下角，没见过面。", ""),
            ("我去那边看过了，也是桌面。", ""),
            ("你把我放哪，哪就是中间。", ""),
            ("听说右键里有玉米。", ""),
            // Itself.
            ("我没发呆，我在蓄力。", "蓄吧"),
            ("我浮得起来，靠的是心态。", ""),
            ("我的左脚今天比较有主见。", ""),
            ("我会三种泳姿，都是坐着。", ""),
            ("太深的水，我礼貌地不下。", ""),
            ("有根羽毛想独立，我同意了。", ""),
            ("我还没见过自己的背。", "很可靠"),
            ("我一张嘴，就是自我介绍。", "久仰"),
            ("喵。……我在学外语。", "很标准"),
            ("我闭上眼，你就看不见我了。", "人呢"),
            ("想过当一朵云，我怕高。", ""),
            ("给你表演一个不动。完毕。", "好演技"),
            ("我在练威严，你别笑。", ""),
            ("研究发现，我坐着站着一样高。", ""),
            ("打了个盹，梦见在打盹。", ""),
            ("世界我走过，大约一米。", ""),
            ("我长大想当鸭子。快了。", "已经是了"),
            ("蛋壳我还留着，算老家。", "常回去"),
            ("有人说我圆。我说谢谢。", ""),
            ("白是天生的，圆是攒的。", ""),
            ("有颗汤圆叫我大哥，我应了。", ""),
            ("下雪天，我只剩一张嘴。", ""),
            ("名字里两个嘎，一个备用。", ""),
            ("甩一下尾巴，就算句号。", ""),
            ("侧着看你，这只眼比较准。", ""),
            ("单脚站着，另一只在放假。", ""),
            ("水里捞了半天，捞到一个我。", ""),
            ("跟鱼比不眨眼，我输了。", "它作弊"),
            // The world.
            ("刚才有阵风，没说找谁。", ""),
            ("那片云像玉米，我看了很久。", "像的"),
            ("下雨，是云在抖毛。", ""),
            ("西瓜的钥匙是勺子。", ""),
            ("乌龟不急，它一直在家。", ""),
            ("有朵花开了，我没催它。", ""),
            ("地球在转，我抓稳了。", ""),
            ("隔壁小鸡说它会飞，我没拆穿。", ""),
            ("影子跟了我一天，让它坐会儿。", ""),
            ("我存了一点太阳，晚上用。", "分我点"),
            ("椅子有四条腿，从不乱跑。", "真懂事"),
            ("晴天的时候，雨伞在想什么。", "想下雨"),
            ("把头伸进水里看，天是湿的。", ""),
            ("这儿风水好。没风，也没水。", ""),
            // Thoughts.
            ("我想好了，先不想了。", ""),
            ("有个主意，先放你那儿。", ""),
            ("烦恼我埋了，忘了埋哪儿。", "别找了"),
            ("什么都没发生，记录一下。", ""),
            ("我赢了。跟谁不重要。", ""),
            ("我想出名，又怕吵。", "我认识你"),
            ("我刚数过自己，还是一只。", ""),
            ("我的想法不多，但都很软。", ""),
            ("吃饭，睡觉，圆。我很忙。", ""),
            ("这句话，我憋了半小时。", ""),
            ("我看了看前途，是桌面。", "一片平坦"),
            ("圆的东西，都不太着急。", ""),
            ("我跟枕头说好了，晚上见。", ""),
            ("在孵了。先别问孵什么。", ""),
            ("跟你说件事：没什么事。", "那就好"),
            // The two of us.
            ("有心事可以捏我，我不外传。", ""),
            ("给你看个东西。……是我。", ""),
            ("一个是坐着，两个是聚会。", "干杯"),
            ("你看了我一眼，我数着呢。", "再看一眼"),
            ("桌面上我最软，不用投票。", "全票通过"),
            ("我安静了半天，你听见没。", "听见了"),
            ("出壳那天，我第一眼看见你。", ""),
            ("水往低处流，我往你这儿流。", ""),
            ("我不挑地方，我挑旁边是谁。", "荣幸"),
        ],
        Say::Praise => &[
            ("你是我见过最会当你的。", "你也是"),
            ("你捏我的时候，手很轻。", ""),
            ("你的椅子应该很喜欢你。", ""),
            ("今天又认识你一点点。", "多指教"),
            ("有你在，桌面都坐直了。", ""),
            ("我站你这边，你看我的脚。", "看到了"),
            ("换我早就躺下了，你真行。", ""),
            ("跟你同桌，我很有面子。", "我也是"),
            ("你关窗口的样子，很果断。", ""),
            ("你光是在，就已经很好了。", ""),
            ("给你一个嘎，不随便给的。", "收下了"),
            ("这么多图标，我最信你。", ""),
        ],
        // True of a feather as well as of a bottle cap.
        Say::Found => &[
            ("给你。挑了半天，数它最好。", "眼光真好"),
            ("不是礼物，是多了一个。", "那我收下"),
            ("它看了我一眼，我就带来了。", ""),
            ("你先收着，我怕坐坏了。", ""),
            ("本来想留着，它说想跟你。", ""),
            ("这个好。好在哪儿，它知道。", ""),
            ("放你这儿，我常来看它。", ""),
        ],
        // Half an hour or all day: nothing here may say how long. After it, it is silent.
        Say::Brood => &[
            ("你忙，我孵个蛋。", ""),
            ("有个朋友托我照看一颗蛋。", ""),
            ("从现在起，我是一个窝。", ""),
            ("你专心，我也专心，它也专心。", ""),
            ("这颗蛋喜欢听打字声。", ""),
            ("坐下就不走了，这次有理由。", ""),
            ("嘴先收起来，蛋在睡。", ""),
        ],
        Say::Brooding => &[
            ("帮朋友孵的。", ""),
            ("轻点，它在长。", ""),
            ("捏我可以，蛋不行。", ""),
            ("我没动，是它翻了个身。", ""),
            ("现在不能站，它会着凉。", ""),
            ("里面是谁？我也没问。", ""),
            ("孵蛋就是坐着，我很有天分。", ""),
            ("它问你是谁。我说是同桌。", ""),
            ("左边比右边热，我匀一匀。", ""),
            ("我在上班，工作是热。", ""),
            ("弹归弹，蛋归蛋。", ""),
            ("它还没想好几点出来。", ""),
            ("没睡，我在听它。", ""),
            ("嘘。……好，它没醒。", ""),
            ("再捏，它要学会笑了。", ""),
        ],
        // The friend was a corn cob, then. Some of the credit belongs to people: they have kept still for so long.
        Say::BroodDone => &[
            ("开了！……是一粒玉米。", ""),
            ("是个玉米。长得像我朋友。", ""),
            ("你真坐得住，蛋都服了。", ""),
            ("孵了这么久，一人半粒。", "大的给你"),
            ("刚才那么安静，是我们俩干的。", ""),
            ("你忙完一段，我孵完一粒。", ""),
            ("朋友说，这粒归你。", ""),
            ("还好没太热，差点成爆米花。", ""),
        ],
        Say::Rest => &[
            ("我去看看窗外还在不在。", "一起看"),
            ("桌面我看着，你去转转。", ""),
            ("水杯一直在看你，我替它说。", ""),
            ("我想给你倒杯水，翅膀滑。", ""),
            ("伸了个懒腰，多的分你。", "接住了"),
            ("椅子想一个人待会儿。", "成全它"),
            ("远处好像有点什么，你看。", ""),
            ("我坐太久，屁股都方了。", "我也是"),
            ("抖了抖毛，困掉了一地。", ""),
        ],
        Say::Monday => &[
            ("周一是方的，我陪你磨圆。", "一起磨"),
            ("先坐下，周一会自己走的。", ""),
            ("想叹气的话，往我这边叹。", "叹完了"),
            ("周一来得真早，没跟我商量。", ""),
            ("我身上还有点周末的味道。", "借我闻闻"),
            ("周一也怕周一，它跟我说的。", ""),
            ("周一的我，还差一半没到。", ""),
        ],
        Say::Friday => &[
            ("周末到门口了，在擦脚。", "快请进"),
            ("尾巴先下班了。", ""),
            ("再划两下就到岸了。", "到岸了"),
            ("今天的钟，走得有点飘。", ""),
            ("我提前练习了一下躺。", ""),
            ("这周很圆满。字面意思。", ""),
        ],
        // Two in a night at most. It keeps people company; when to sleep is their business.
        Say::LateNight => &[
            ("灯给你留着。", ""),
            ("小声说一句：我还在。", "我也在"),
            ("你忙，我帮你看着月亮。", ""),
            ("不催你。困了有半边被子。", ""),
            ("月亮也没睡，我们三个。", "都在呢"),
            ("我数羊，羊在数我。", ""),
            ("外面静得能听见灯。", ""),
            ("昨天下班了，今天还没来。", ""),
            ("翅膀短，精神上拍拍你。", "拍到了"),
            ("水杯和我，都醒着。", ""),
        ],
        Say::Play => &[
            ("绳子呢？脚丫有点痒。", "来跳"),
            ("来不来？我让你一只脚。", "来就来"),
            ("绳子在看我，有话要说。", "去跳绳"),
            ("腿里有几下，还没跳出来。", "跳出来"),
            ("小鸡说它们有空。我也有。", "开跳"),
            ("我坐够了，想悬空一会儿。", "悬空去"),
        ],

        // The lower, the fewer words. Never a question why nobody came.
        Say::Lonely => &[
            ("今天有点长。", "陪你"),
            ("我攒了一个嘎，等你有空。", "现在有空"),
            ("跟影子玩了一局，平了。", ""),
            ("空气今天有点厚，推不动。", ""),
            ("脸有点紧，好像该弹弹了。", ""),
            ("角落我都坐过了，一共四个。", ""),
            ("试音：嘎。……还能用。", ""),
            ("手要是闲着，我这儿有脸。", ""),
            ("不是想你，是路过想到你。", "我也路过"),
            ("拍了拍自己，手法一般。", "我来"),
            ("跟水杯聊了两句，它话少。", ""),
            ("有点闷，像没拧开的瓶子。", "帮你拧"),
        ],
        Say::Sad => &[
            ("今天桌面有点大。", "坐你边上"),
            ("今天的圆，有一点扁。", "我坐过来"),
            ("没什么劲，毛也趴着。", "坐会儿"),
            ("我在，就是慢一点。", "陪你慢"),
            ("先不说话，坐着。", "一起坐"),
            ("今天不太想跳。", "那就坐着"),
            ("弹性还在，就是藏起来了。", "陪着等"),
            ("看看水，也行。", "一起看"),
        ],
        Say::Gloom => &[
            ("……", "我在"),
            ("心里在下雨，不大，没停。", "陪你淋"),
            ("不用逗我，坐旁边就行。", "坐下了"),
            ("我说不上来。", "坐着就好"),
            ("今天的我有点沉。", "靠着我"),
            ("没事，我坐一会儿就好。", "陪你坐"),
            ("饭放着吧，等会儿。", "先坐会儿"),
        ],
        Say::Sitting => &[
            ("嗯。", ""),
            ("这样挺好。", ""),
            ("雨小一点了。", ""),
            ("不说话也行。", ""),
            ("你忙你的，我靠着。", ""),
            ("你这边，好像没下雨。", ""),
        ],
        Say::Rescued => &[
            ("好一点了，就一点。", "一点也好"),
            ("谢谢你没催我。", ""),
            ("明天可能还会下，没关系。", "我还在"),
            ("能站起来了，你看。", "看到了"),
            ("刚才弹了一下。还会弹。", ""),
            ("云有点不好意思，先走了。", ""),
        ],

        // The button always says the same: people must know at a glance what it does.
        Say::Leaving => &[
            ("我去水边待一会儿。", "再坐会儿"),
            ("去芦苇塘，姨妈也在那儿。", "再坐会儿"),
            ("不怪谁，就是想透透气。", "再坐会儿"),
            ("信上写了几点回。", "再坐会儿"),
            ("去当一会儿野鸭，就一会儿。", "再坐会儿"),
            ("位置先空着，我还要坐的。", "再坐会儿"),
        ],
        Say::Stay => &[
            ("那我不走了，坐会儿。", ""),
            ("包先放下。", "放这儿"),
            ("好，水边明天也在。", ""),
            ("嗯，这儿也有水声。", ""),
            ("鞋都没穿，正好不走了。", ""),
        ],
        Say::Packing => &[
            ("带一根草就够了。", ""),
            ("被子不带，还回来睡。", ""),
            ("这粒玉米，路上吃。", ""),
            ("装好了，一点也不重。", ""),
            ("包很小，装的都是大事。", ""),
        ],
        // The first of them is for its first trip.
        Say::Note => &[
            ("第一次自己出门，有点紧张。地方不远，芦苇塘第三丛。想叫我就叫，听不听得见，看风。", ""),
            ("我去当一会儿野鸭。脑袋里下了点雨，想去看看真的水。不怪谁，鸭子有时候就这样。", ""),
            ("今天没什么力气，去水边歇歇。你忙你的，别等我吃饭。我认得路，鸭子都认得。", ""),
            ("出门散心。带了：一根草，三粒玉米，一点点难过。回来会少带一样。", ""),
            ("我走得慢，所以回来也要一会儿。桌上的脚印先别擦，我踩着它们回来。", ""),
            ("不是离家，是出差。派我去的是我，批准的也是我。被子别叠，晚上还要睡。", ""),
            ("去看看别的水，看完就回来。信的背面写着：真不在。不用翻了。", ""),
        ],
        // In this order: just gone, over there, at night, nearly home.
        Say::Sign => &[
            ("刚走。信在石头下面。", ""),
            ("在芦苇塘。有水，有饭。", ""),
            ("天黑了，姨妈送我回来。", ""),
            ("往回走了，走得慢。", ""),
        ],
        // Told like a story. Every call gets an answer, or people think the program is broken.
        Say::NotHere => &[
            ("信的背面写着：真不在。", ""),
            ("水面上，一圈波纹还没散。", ""),
            ("很远的地方，嘎了一声。", ""),
            ("芦苇晃了晃，又装没动。", ""),
            ("远处嘎了一声，又捂住了。", ""),
            ("它听见了，还想待会儿。", ""),
            ("风把声音吹到对岸去了。", ""),
            ("一行湿脚印，走到水边就没了。", ""),
        ],
        Say::CallWait => &[
            ("刚叫过，让它听一会儿。", ""),
            ("声音还在路上。", ""),
            ("水面还没静下来。", ""),
            ("芦苇说：刚才那声，收到了。", ""),
            ("那一声正在过桥。", ""),
        ],
        Say::CallNight => &[
            ("姨妈提着灯，送它往回走。", ""),
            ("天黑了，它走得慢一点。", ""),
            ("月亮照着呢，路看得见。", ""),
            ("嘘，别的鸭子都睡了。", ""),
            ("它一边走，一边打哈欠。", ""),
        ],
        Say::CallFar => &[
            ("嘎……", ""),
            ("听见了！再坐一会儿。", ""),
            ("在看鱼，快看完了。", ""),
            ("这边的风刚好，等等我。", ""),
            ("在学芦苇站着，快会了。", ""),
        ],
        Say::CallNear => &[
            ("在收拾了，草不好打包。", ""),
            ("走到桥上了，桥上风大。", ""),
            ("看得见家了，小小的。", ""),
            ("嘎！快了快了。", ""),
            ("还有四十步，我数着呢。", ""),
        ],
        Say::Comes => &[
            ("听见了，一路听见的。", "慢点跑"),
            ("正好走累了。", "歇歇"),
            ("来了来了，脚丫湿的。", "没事"),
            ("你一叫，我的脚就自己走了。", ""),
            ("刚好想回来，被你抢先了。", "我先的"),
        ],
        Say::SnackGone => &[
            ("盘子里少了一口，旁边有个湿脚印。", ""),
            ("吃的没了，盘子舔过。", ""),
            ("留了一半，纸条说：给你的。", ""),
            ("有人来过，走路带水。", ""),
            ("盘子转了个方向，像是有人不好意思。", ""),
        ],
        Say::Lamp => &[
            ("灯亮着，芦苇塘那边看得见。", ""),
            ("它朝这边看了一眼。", ""),
            ("灯留着，不急。", ""),
            ("有只小虫子先到了。", ""),
            ("灯不大，够照亮一条回来的路。", ""),
        ],
        Say::Postcard => &[
            ("碰到一只乌龟，我们谁也没说话，很好。", ""),
            ("这边的云很低，我替你摸了一下。", ""),
            ("这边真下雨了。真的雨比心里的好躲。", ""),
            ("捡到一片荷叶，正好给你当鼠标垫。", ""),
            ("姨妈的汤里有三种草，我只认识一种。", ""),
            ("试着当了一会儿野鸭。野鸭不认识我，我也不认识它们，打了招呼。", ""),
            ("这里没有桌面，东西都放在地上。", ""),
        ],
        Say::Aunt => &[
            ("它在我这儿，吃了两碗，放心。", ""),
            ("没哭，就是发呆。发呆好。", ""),
            ("被子够，鹅毛的，我自己的。", ""),
            ("路上我送它到桥头。", ""),
            ("它说你那儿的桌面软。我说桌面哪有软的，它说有。", ""),
            ("跟我的孩子们排队走路，它排最后，走得最直。", ""),
        ],
        Say::Back => &[
            ("我回来了。", "回来啦"),
            ("野鸭不好当，没人捏脸。", "欢迎回来"),
            ("雨停了一大半。", ""),
            ("家里味道没变。", ""),
            ("脚丫湿的，先站一会儿。", "进来吧"),
            ("我没走远，是路走远了。", ""),
            ("外面都看过了，没有你。", ""),
        ],
        // One for each of props/souvenir.rs, in its order.
        Say::Gift => &[
            ("一根羽毛。不是我的，问过了。", ""),
            ("莲蓬。数过了，每间都有人。", ""),
            ("红树叶。风给我的，我转交。", ""),
            ("瓶盖。它自己滚过来的。", ""),
            ("四叶草。我数了三遍。", ""),
            ("小贝壳，里面有一点海。", ""),
            ("松果。长得像生气，其实没有。", ""),
            ("玻璃珠。里面那个小的也是你。", ""),
        ],
        Say::MadeUp => &[
            ("那，还坐老位置。", "老位置"),
            ("你捏一下，看还弹不弹。", ""),
            ("嘎。这声是满的。", "听出来了"),
            ("以后下雨了，就坐你旁边。", "说好了"),
            ("我的头有点重，放你这儿。", ""),
        ],
        Say::Moody => &[
            ("雨还剩几滴，不碍事。", "我在"),
            ("我发会儿呆，没事。", "发吧"),
            ("慢一点，但在好了。", "不急"),
            ("刚才沉了一下，过去了。", ""),
            ("今天的弹性，有七成。", ""),
        ],

        Say::Returned => &[
            ("我什么都没碰。你好。", "我信"),
            ("帮你看着，没人来。", "谢啦"),
            ("椅子还热，我坐了一下。", "难怪"),
            ("鼠标动过一下，是风。", "是风"),
            ("刚打了个盹，你就来了。", ""),
            ("没想你。就看了几次门。", ""),
            ("桌面很乖，我比它还乖。", ""),
        ],
        Say::ShowOver => &[
            ("刚才我特别安静。", "真乖"),
            ("那里面有鸭子吗？", "下次有"),
            ("演完了？我没敢翻身。", ""),
            ("散场了，抖抖毛。", ""),
            ("刚才那么大一块，我让的。", ""),
        ],
        Say::Unhide => &[
            ("没偷看你屏幕。", "我信"),
            ("刚好打完盹。", ""),
            ("出来了。脚没麻。……有点。", ""),
            ("背面我看过了，没什么。", ""),
            ("噗。展开好了。", ""),
        ],
        Say::ClockJump => &[
            ("钟打了个嗝。", ""),
            ("钟动了一下。不是我碰的。", ""),
            ("时间跳了一下。我老了吗？", "还是圆的"),
            ("钟说它的，我听肚子的。", ""),
            ("时间绊了一下，我扶住了。", ""),
            ("那午觉算睡过了没有。", ""),
        ],

        // These must be true of one pinch and of a thousand.
        Say::Diary => &[
            ("被捏了%下。脸圆了一点。", ""),
            ("第%下最舒服，我没告诉你。", "我猜到了"),
            ("今天弹了%下，弹簧说值。", ""),
            ("收到%下，存在脸上了。", ""),
            ("%下。我闭着眼都数得清。", ""),
            ("今天%下，有一下特别轻。", ""),
            ("日记：捏%下，一下没白捏。", ""),
            ("一共%下。明天从一数起。", ""),
        ],
        // It had a good day all the same.
        Say::DiaryNone => &[
            ("今天被捏了零下。不是说天气。", ""),
            ("今天的脸，原封没动。", ""),
            ("弹簧歇了一天，明天更弹。", ""),
            ("日记：自己圆了一天。", "圆得好"),
            ("空白页也是一页，我画了个圆。", ""),
            ("今天你忙，我也忙着坐。", ""),
            ("今天很静，听见自己长毛了。", ""),
        ],
        Say::Sleepy => &[
            ("没困，我在练习闭眼。", ""),
            ("眼皮先睡，我随后到。", ""),
            ("哈……欠。欠你一个。", ""),
            ("床在叫我，声音很小。", ""),
            ("刚睡着了一秒，很值。", ""),
            ("头有点重，里面是今天。", ""),
            ("我去铺床，你慢慢来。", ""),
        ],
        Say::Watch => &[
            ("今晚不睡，等新的一年。", ""),
            ("年要来了，总得有鸭子在。", ""),
            ("床在喊我，今晚假装没听见。", ""),
            ("旧的一年还没走，我送送。", ""),
            ("困？没有。眼皮在练举重。", ""),
        ],
        Say::GoodNight => &[
            ("我先睡，你负责关灯。", "晚安"),
            ("晚安，梦里给你留了位子。", ""),
            ("我去梦里看看，有事捏我。", ""),
            ("被子拉好了，封口了。", ""),
            ("晚安。左脚已经睡着了。", ""),
            ("晚安。外面就交给你了。", ""),
            ("被子，来！", ""),
        ],
        // The first three belong to what it did that day: skipping, a meal, being pinched.
        Say::SleepTalk => &[
            ("……九十九……一百……", ""),
            ("……再来一口……就一口……", ""),
            ("……别捏……嘿嘿……", ""),
            ("……这个……第一好吃……", ""),
            ("……绳子……坐下……", ""),
            ("……飞起来了……别告诉地……", ""),
            ("……你也来啦……", ""),
            ("……云是甜的……", ""),
            ("……把月亮……藏起来……", ""),
            ("……圆的……都是圆的……", ""),
        ],
        Say::NotNow => &[
            ("唔……", ""),
            ("嗯？……是你呀。没事了。", ""),
            ("嘎……已下班……明天请早。", ""),
            ("嗯……脸睡着了，轻点。", ""),
            ("……明天……弹给你……", ""),
            ("唔……再五个梦……", ""),
        ],
        Say::TuckedIn => &[
            ("嗯……脚也盖到了。", ""),
            ("……现在我是馅了……", ""),
            ("……梦也盖好了……", ""),
            ("……下巴那儿……对……", ""),
            ("暖和……先别动……", ""),
        ],
        Say::LampOff => &[
            ("黑了。……你还在吧。", "在呢"),
            ("嗯，黑得刚刚好。", ""),
            ("灯睡了，该我了。", ""),
            ("暗一点，梦才看得清。", ""),
            ("好……我也关了……", ""),
        ],
        Say::ComeIn => &[
            ("进来吧，尖的那头朝外。", ""),
            ("给你留了半边，热的。", ""),
            ("进来……把风关在外面。", ""),
            ("嘘……脚放这儿。", ""),
            ("挤一挤，暖得快。", ""),
        ],
        Say::WakeUp => &[
            ("嗯？我睡到哪儿了。", ""),
            ("我没睡，我在等你叫。", ""),
            ("等下，眼睛还在路上。", ""),
            ("梦刚到好吃的地方。", ""),
            ("起来了。被子没起来。", ""),
            ("陪你一会儿。枕头不知道。", ""),
        ],
        Say::GoodMorning => &[
            ("早。枕头上的印子是我的脸。", "真像"),
            ("早。被子我叠好了，别看。", ""),
            ("早。梦里的玉米没带出来。", ""),
            ("伸个懒腰，又弹回来了。", ""),
            ("天亮了，我批准的。", "批得好"),
            ("早。我醒了三分之二。", ""),
            ("昨晚梦见你了，你在捏我。", ""),
        ],
        Say::Nap => &[
            ("太阳没睡，我替它睡会儿。", ""),
            ("白天的梦比较亮。", ""),
            ("不困。躺着也能不困。", ""),
            ("先眯一下，尾巴醒着。", ""),
            ("饭要躺平了才匀。", ""),
            ("一会儿就起，被子作证。", "我也作证"),
            ("帽子一戴，天就黑了。", ""),
        ],
        Say::LampOn => &[
            ("灯醒了。我没醒。", ""),
            ("唔……天亮得有点小。", ""),
            ("开着也行，我有眼皮。", ""),
            ("梦里忽然出太阳了。", ""),
            ("要找什么？我闭着眼帮你。", ""),
            ("亮了。……你是来看我的吧。", "被你发现了"),
        ],
        Say::Hauled => &[
            ("搬可以，别开灯。", ""),
            ("床走了。我没走。", ""),
            ("……这趟是夜车……", ""),
            ("嗯……到站再说。", ""),
            ("搬吧，我不下床。", ""),
        ],
        Say::Arrived => &[
            ("……到站了？", ""),
            ("……这站不下。", ""),
            ("……停了？我还在开。", ""),
            ("……票在枕头底下。", ""),
            ("……到哪儿都是被窝。", ""),
        ],
        Say::Elsewhere => &[
            ("我昨晚不是睡这儿的。", ""),
            ("梦里坐了趟车，原来是真的。", ""),
            ("床自己走的，我没帮忙。", "我信"),
            ("睡一觉，屏幕挪了。", ""),
            ("新地方。我闭着眼挑的。", ""),
        ],
        Say::MorningAfter => &[
            ("昨晚辛苦了。今天我走慢点。", ""),
            ("昨晚你跟月亮比，是你赢了。", ""),
            ("昨晚很厉害，今天可以不厉害。", "今天不厉害"),
            ("早。昨晚给你留的灯，还温着。", ""),
            ("昨天有点长，今天给你剪短点。", "剪吧"),
            ("昨晚的晚安没用上，给你留着。", "今晚用"),
        ],
        Say::SignUp => &[
            ("这边交给我，还有牌子。", ""),
            ("举稳了，你慢慢来。", ""),
            ("字朝外，我检查过了。", ""),
            ("从现在起，我是门面。", ""),
            ("有人来，我就看看牌子。", ""),
            ("放心，我比牌子还木。", ""),
            ("两只翅膀都上岗了。", ""),
        ],
        Say::SignPose => &[
            ("站好了，要拍一张吗？", "拍一张"),
            ("脸已经摆好了，随时。", "拍一张"),
            ("拍下来，粘到聊天里。", "拍一张"),
            ("牌子我举，话算你的。", "拍一张"),
            ("这面比较圆，拍这面。", "拍这面"),
        ],
        Say::SignYear => &[
            ("连笑都替你笑好了，你发就行。", "拍一张"),
            ("彩纸是我撒的，我不扫。", "拍一张"),
            ("发给谁都行，就说是我说的。", "拍一张"),
            ("嘴上不说，牌子上说了。", "拍一张"),
            ("举一次，管到下回。", "拍一张"),
        ],
        // (Whoever sweeps in those days sweeps the luck out of the house.)
        Say::SignSpring => &[
            ("年我替你拜，红包归我。", "拍一张"),
            ("过年不能扫地，正好。", "拍一张"),
            ("年年就这三个字，管用。", "拍一张"),
            ("我这样拜年，不费膝盖。", "拍一张"),
            ("红的不够？我脸上有两块。", "拍一张"),
        ],
        Say::SignBack => &[
            ("你回来了，牌子还没。", "收起来"),
            ("还举着呢。先放下？", "放下吧"),
            ("还要举吗？我都行。", "歇会儿"),
            ("我可以一直举。也可以不。", "那就不"),
        ],
        Say::Held => &[
            ("替你举了%，没人来。", "辛苦啦"),
            ("有人看了我一眼，我没说。", ""),
            ("一直在站岗，没闭过眼。", "真的吗"),
            ("举了%，中间只换过手。", ""),
            ("牌子还你，翅膀先酸着。", "揉揉"),
            ("来过一只蚊子，我说你不在。", ""),
            ("%，我一声没吭。", ""),
            ("回来啦？我都快长成木头了。", ""),
            ("站了%，脚底有点平。", ""),
            ("字没掉，我数过了。", ""),
        ],
        // The first of these three each is the plainest: that one stands beside the count of a game.
        Say::Copied => &[
            ("拍好了，去聊天里粘贴。", ""),
            ("拍好了，我没眨眼。", ""),
            ("底是透明的，我不是。", ""),
            ("复制好了。原来的还在这。", ""),
            ("粘贴就行，我不重。", ""),
            ("咔嚓。这张我比较圆。", ""),
        ],
        Say::Saved => &[
            ("拍好了，在下载里。", ""),
            ("存成图片了，放进了下载。", ""),
            ("剪贴板没空，先存下来了。", ""),
            ("这张去了下载，没折角。", ""),
        ],
        Say::NotCopied => &[
            ("没拍成。我再站会儿。", ""),
            ("剪贴板正忙，等会儿再拍。", ""),
            ("这张没存上，不怪你。", ""),
            ("唔，咔嚓了个空。", ""),
        ],
    }
}

/// One of them; all come once before one comes again.
pub fn pick(s: Say, bags: &mut Bags, rng: &mut Rng) -> Line {
    let all = lines(s);
    all[bags.draw(NAMES[s as usize], all.len(), rng)]
}

/// Number `i` of them, from 0, where the order means something: the signs, what it brings back, and the letters it
/// leaves. There the first is for its first trip only: after the last one comes the second again.
pub fn nth(s: Say, i: usize) -> Line {
    let all = lines(s);
    all[if i < all.len() { i } else { 1 + (i - all.len()) % (all.len() - 1) }]
}

/// Says one of them.
pub fn tell(s: Say, b: &mut Bubble, bags: &mut Bags, rng: &mut Rng) {
    let (words, reply) = pick(s, bags, rng);
    if reply.is_empty() { b.say(words) } else { b.say_and_hear(words, reply, then(s)) }
}

/// Says goodbye before it hides. `corner`: there is something in the lower right corner that brings it back.
pub fn tell_hiding(corner: bool, b: &mut Bubble, bags: &mut Bags, rng: &mut Rng) {
    let all = lines(Say::Hiding);
    b.say(all[bags.draw(NAMES[Say::Hiding as usize], if corner { all.len() } else { all.len() - 2 }, rng)].0)
}

/// Says that they have known each other for `n` days.
pub fn tell_days(n: u32, b: &mut Bubble, bags: &mut Bags, rng: &mut Rng) {
    tell_number(Say::Days, n, b, bags, rng)
}

/// Reads out what it has written in its diary, before it goes to bed: today it was pinched `n` times.
pub fn tell_diary(n: u32, b: &mut Bubble, bags: &mut Bags, rng: &mut Rng) {
    if n == 0 { tell(Say::DiaryNone, b, bags, rng) } else { tell_number(Say::Diary, n, b, bags, rng) }
}

/// Says one of them with a number in it, where "%" is.
fn tell_number(s: Say, n: u32, b: &mut Bubble, bags: &mut Bags, rng: &mut Rng) {
    let (words, reply) = pick(s, bags, rng);
    let words = words.replace('%', &n.to_string());
    if reply.is_empty() { b.say(&words) } else { b.say_and_hear(&words, reply, None) }
}

/// Says how it was to hold up the sign for so many minutes.
pub fn tell_held(minutes: u32, b: &mut Bubble, bags: &mut Bags, rng: &mut Rng) {
    let (words, reply) = pick(Say::Held, bags, rng);
    let halves = (minutes + 15) / 30;
    let time = match (minutes, halves % 2) {
        (0..60, _) => format!("{minutes}分钟"),
        (_, 0) => format!("{}小时", halves / 2),
        _ => format!("{}个半小时", halves / 2),
    };
    let words = words.replace('%', &time);
    if reply.is_empty() { b.say(&words) } else { b.say_and_hear(&words, reply, None) }
}

/// Which day with people this is, if it is one to speak of: the 7th, 30th, 100th and 200th, and whenever a year is
/// full. The day it hatched is the first, and days change at midnight. A year is 365 days here, whatever the
/// calendar says: people are to see in the number what it stands for.
pub fn days(born: f64, now: Now) -> Option<u32> {
    // Still in the egg; or the clock was set back.
    if born <= 0.0 || born > now.unix {
        return None;
    }
    let n = now.date() + 1 - now.later(born - now.unix).date();
    (matches!(n, 7 | 30 | 100 | 200) || n % 365 == 0).then_some(n)
}

/// Lunar new year's day, the dragon boats (the fifth day of the fifth month) and the full moon of autumn (the
/// fifteenth of the eighth): month and day, from 2026 on. After the tables of the Hong Kong Observatory; worked out
/// again from the new moons, with the same result. In 2027 and 2030 the moon is new only minutes from midnight, and
/// some calendars are a day off.
const MOONS: [[(u8, u8); 3]; 15] = [
    [(2, 17), (6, 19), (9, 25)], // 2026, horse
    [(2, 6), (6, 9), (9, 15)],   // 2027, goat
    [(1, 26), (5, 28), (10, 3)], // 2028, monkey (two fifth months: the first one counts)
    [(2, 13), (6, 16), (9, 22)], // 2029, rooster
    [(2, 3), (6, 5), (9, 12)],   // 2030, dog
    [(1, 23), (6, 24), (10, 1)], // 2031, pig (two third months)
    [(2, 11), (6, 12), (9, 19)], // 2032, rat
    [(1, 31), (6, 1), (9, 8)],   // 2033, ox (two eleventh months)
    [(2, 19), (6, 20), (9, 27)], // 2034, tiger
    [(2, 8), (6, 10), (9, 16)],  // 2035, rabbit
    [(1, 28), (5, 30), (10, 4)], // 2036, dragon (two sixth months)
    [(2, 15), (6, 18), (9, 24)], // 2037, snake
    [(2, 4), (6, 7), (9, 13)],   // 2038, horse
    [(1, 24), (5, 27), (10, 2)], // 2039, goat (two fifth months: the first one counts)
    [(2, 12), (6, 14), (9, 20)], // 2040, monkey
];

/// The festival that is today, if there is one; of new year's day the first five minutes are midnight. After 2040 it
/// knows only the turn of the year.
pub fn festival(now: Now) -> Option<Say> {
    let today = (now.month, now.day);
    match today {
        (12, 31) => return Some(Say::YearsEnd),
        (1, 1) => return Some(if now.minutes() < 5 { Say::Midnight } else { Say::NewYear }),
        _ => {}
    }
    // Nobody tells us the year. Reckoned like this it may be wrong around new year, when none of the others is near.
    let year = 1970 + (now.unix / 31_556_952.0) as usize;
    let &[spring, boats, moon] = MOONS.get(year.checked_sub(2026)?)?;
    // From January to February days that follow each other are numbers that do.
    let n = |(month, day): (u8, u8)| month as i32 * 31 + day as i32;
    if (-1..=2).contains(&(n(today) - n(spring))) {
        Some(Say::Spring)
    } else if today == (2, if year % 4 == 1 { 3 } else { 4 }) {
        // When the sun stands at 315 degrees, in China: six hours later every year, until a leap year makes up for it.
        Some(Say::SpringStarts)
    } else if today == boats {
        Some(Say::DragonBoat)
    } else if today == moon {
        Some(Say::MidAutumn)
    } else {
        None
    }
}

/// People wish each other a happy new year: from Christmas on to the first days of January, and from the week before the lunar new
/// year until the lanterns are lit. Which of the two it is (`Say::NewYear`, `Say::Spring`), and the date of its first day.
pub fn new_year(now: Now) -> Option<(Say, u32)> {
    match (now.month, now.day) {
        (12, day @ 25..=31) => return Some((Say::NewYear, now.date() + 32 - day as u32)),
        (1, day @ 1..=5) => return Some((Say::NewYear, now.date() + 1 - day as u32)),
        _ => {}
    }
    let year = 1970 + (now.unix / 31_556_952.0) as usize;
    let first = MOONS.get(year.checked_sub(2026)?)?[0];
    (-7..=14).map(|i| now.later(-86_400.0 * i as f64)).find(|d| (d.month, d.day) == first).map(|d| (Say::Spring, d.date()))
}

/// What it is doing, or has just done: the menu speaks of that first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lately {
    Fed,
    /// True: it is still on the stage of that game.
    Played(bool),
    Pinched,
    /// Back from the pond.
    Home,
    Brooding,
    /// It holds up a sign.
    Signing,
    Asleep,
    /// There is food before it; and in its beak.
    Keen,
    Eating,
    /// It is on the stage of a game, and nothing is won yet.
    Skipping,
    Catching,
    /// On its way into bed, and out of it.
    Retiring,
    Rising,
    /// They do something together: which of together::DEEDS. And it is still talking back.
    Doing(usize),
    Balking,
    /// One of its little films, or skipping all by itself: the name of the act.
    Film(&'static str),
    Strolling,
    /// Something else that has no words of its own. But it does not stand about.
    Busy,
}

/// How it feels, for the first line of the menu (fourteen letters at most). When it is low, with a hint at what would
/// do it good. `down`: it is still calm, but nobody has cared for it for some hours; then it does not say how well it is,
/// nor whose fault that would be. The same for a quarter of an hour.
pub fn feels(band: Band, down: bool, lately: Option<Lately>, now: Now) -> &'static str {
    // The hint is worth more to people than what they know already: they have just fed it, played with it, pinched it. (But not
    // while it runs about before them.)
    let low = matches!(band, Band::Sad | Band::Gloom);
    let all: &[&str] = match lately {
        Some(Lately::Asleep) => &["睡着了，呼噜是圆的", "睡着了，脚丫偶尔动一下", "睡得很沉，床也睡着了"],
        Some(Lately::Brooding) => &["在孵蛋，帮朋友的", "一动不动，蛋在下面"],
        Some(Lately::Signing) => &["牌子举着呢，字朝外", "在举牌，翅膀说不酸"],
        Some(Lately::Keen) => &["眼里只有吃的，没别的", "有吃的，别的先放放"],
        Some(Lately::Eating) => &["正吃着，嘴没空说话", "在吃，肚子说还有位子"],
        Some(Lately::Skipping) => &["在跳绳，心先跳起来了", "要跳绳了，腿说它先来"],
        Some(Lately::Catching) => &["看着天呢，要下零食了", "在接零食，嘴先张好了"],
        Some(Lately::Doing(k)) => &crate::acts::together::DEEDS[k].feels,
        Some(Lately::Balking) => &["嘴上说不去，脚快去了", "正在不愿意，马上就好", "嘴还没答应，尾巴答应了", "犟着呢，数到二就去"],
        Some(Lately::Retiring) => &["要睡了，床也想我了", "要睡了，先试一下呼噜", "正上床，腿短，不急"],
        Some(Lately::Rising) => &["刚醒，毛还在睡", "在起床，被子不让走", "起来了，有一半还在床上"],
        Some(Lately::Film("butterfly")) => &["有只蝴蝶，先不动", "蝴蝶来坐坐，我忍着"],
        Some(Lately::Film("book")) => &["在看书，看两页睡一页", "在看书，倒着也好看"],
        Some(Lately::Film("cocoa")) => &["在喝热可可，嘴上留一点", "热可可，吹两口才喝"],
        Some(Lately::Film("bubbles")) => &["在吹泡泡，这个要很大", "在吹泡泡，吹到头上了"],
        Some(Lately::Film("window")) => &["在窗上画画，画个朋友", "对着窗吹口气，好画画"],
        Some(Lately::Film("snow")) => &["在玩雪，做的都像我", "下雪了，做几只小鸭"],
        Some(Lately::Film("flower")) => &["在种花，假装没在看", "花不让看，我看别处"],
        Some(Lately::Film("flap")) => &["在拍翅膀，脚不太信", "在拍翅膀，今天很有劲"],
        Some(Lately::Film("upend")) => &["头在下面，尾巴在上面", "下去看鱼，鱼不在"],
        Some(Lately::Film("rope")) => &["偷偷跳绳，没人看见", "自己跳绳呢，没出声"],
        Some(Lately::Home) => &["刚到家，脚丫还湿着", "回来了，先闻了闻桌面"],
        Some(Lately::Fed) if !low => &["刚吃饱，肚子正圆", "还在回味，嘴没停"],
        Some(Lately::Played(on)) if on || !low => &["脚停了，心还在跳", "腿说累，嘴说没有"],
        Some(Lately::Pinched) if !low => &["刚弹过，还有点晃", "还热着，手感正好"],
        Some(Lately::Strolling) if matches!(band, Band::Happy | Band::Calm) => &["出来走走，没想去哪", "在走路，脚说不远"],
        Some(Lately::Busy) if band == Band::Calm && down => &["有点没精神，还圆着", "叹了口气，很小一口", "劲不多，正用着", "漏了一点气，不碍事", "圆是圆，有点软"],
        Some(Lately::Busy) if band == Band::Calm => &["挺好的，圆圆的", "很稳，四平八圆", "桌面看着呢，没人偷", "心情和肚子一样圆", "稳稳的，没漏气"],
        _ => match band {
            Band::Happy => &["尾巴自己在摇", "看什么都像玉米", "想转圈，忍住了", "圆得很有精神", "在偷着乐，别说出去", "脚在打拍子，没放音乐"],
            Band::Calm if down => &["有点没精神，还圆着", "叹了口气，很小一口", "想动一下，想想算了", "没什么劲，也没什么事", "漏了一点气，不碍事", "尾巴歇着，先不摇了"],
            Band::Calm => &["挺好的，圆圆的", "没什么事，正好", "在发呆，快发完了", "很稳，四平八圆", "在想玉米，也可能没想", "桌面看着呢，没人偷"],
            Band::Low => &["有点闷，想你捏捏", "脸闲着，挺好捏的", "不闷，就是想跳两下", "有点扁，捏捏就圆", "看了眼鼠标，没别的意思", "有点静，绳子也这么说"],
            Band::Sad => &["没力气，想靠着你坐会儿", "毛趴着，坐坐就好", "在看地板，旁边有空位", "有点慢，坐近点就好", "不太想动，有人在旁边就好"],
            Band::Gloom => &["心里在下雨，不用哄，坐坐就好", "雨还没停，坐旁边就好", "不说话，听得见你", "今天很沉，靠一靠就好", "趴成一小团，旁边还有空"],
        },
    };
    // Every day starts one further on: nine o'clock would always say the same.
    let quarter = (now.unix / 900.0) as usize;
    all[(quarter + quarter / 96) % all.len()]
}

/// Answers are not only words: the button does what it says.
fn then(s: Say) -> Option<Wish> {
    Some(match s {
        Say::Hungry => Wish::Eat(Wish::ANY),
        Say::Play => Wish::Rope,
        Say::Sad | Say::Gloom => Wish::Sit,
        Say::Leaving => Wish::Stay,
        Say::SignPose | Say::SignYear | Say::SignSpring => Wish::Copy,
        Say::AskYear | Say::AskSpring => Wish::Sign(NEW_YEAR as u8),
        Say::SignBack => Wish::SignDown,
        Say::AskAutostart => Wish::Autostart,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Read on paper, not in a bubble: longer, and without a button.
    const PAPER: [Say; 6] = [Say::Note, Say::Sign, Say::SnackGone, Say::Lamp, Say::Postcard, Say::Aunt];
    const PINCHED: [Say; 8] =
        [Say::PinchCheek, Say::PinchBelly, Say::PinchWing, Say::PinchBeak, Say::PinchFoot, Say::PinchHead, Say::PinchTail, Say::Brooding];
    /// Said once in its life.
    const ONCE: [Say; 4] = [Say::HintPinch, Say::HintLift, Say::HintMenu, Say::AskAutostart];

    const DAY: f64 = 86_400.0;
    /// Noon in China, 1 January 2026.
    const NOON: Now = Now { unix: 1_767_240_000.0, hour: 12, minute: 0, month: 1, day: 1, weekday: 4 };

    fn all() -> impl Iterator<Item = (Say, &'static str, &'static str)> {
        ALL.iter().flat_map(|&s| lines(s).iter().map(move |&(words, reply)| (s, words, reply)))
    }

    #[test]
    fn there_is_enough_to_say() {
        assert!(lines(Say::Chat).len() >= 60);
        for s in PINCHED.into_iter().chain([Say::Petted, Say::Yummy, Say::Hungry, Say::Happy, Say::Praise, Say::Lonely]) {
            assert!(lines(s).len() >= 12, "{s:?}");
        }
        for &s in ALL {
            assert!(lines(s).len() >= if ONCE.contains(&s) { 2 } else { 4 }, "{s:?}");
        }
        assert_eq!(lines(Say::Sign).len(), 4);
    }

    #[test]
    fn it_fits_the_bubble_and_the_button() {
        for (s, words, reply) in all() {
            let most = if PAPER.contains(&s) { 60 } else { 16 };
            // Ten years of days; a whole day with the sign.
            let words = words.replace('%', if s == Say::Held { "10个半小时" } else { "3650" });
            assert!((1..=most).contains(&words.chars().count()), "{s:?}: {words}");
            assert!(reply.is_empty() || (2..=6).contains(&reply.chars().count()), "{s:?}: {reply}");
        }
    }

    /// When they are to be read it is as good as gone.
    #[test]
    fn its_last_words_are_few() {
        for (s, words, _) in all().filter(|a| matches!(a.0, Say::Hiding | Say::Bye)) {
            assert!(words.chars().filter(|c| !"，。！".contains(*c)).count() <= 6, "{s:?}: {words}");
        }
    }

    #[test]
    fn nothing_is_said_twice() {
        let mut said = HashSet::new();
        for (s, words, _) in all() {
            assert!(said.insert(words), "{s:?}: {words}");
        }
    }

    #[test]
    fn it_is_set_in_chinese() {
        for (s, words, reply) in all() {
            let numbers = words.matches('%').count();
            assert!(numbers == matches!(s, Say::Days | Say::Diary) as usize || s == Say::Held && numbers == 1, "{s:?}: {words}");
            for t in [&words.replace('%', "7"), reply] {
                assert!(!t.chars().any(|c| c.is_ascii() && !c.is_ascii_alphanumeric()), "{s:?}: {t}");
            }
            assert!(words.ends_with(['。', '！', '？', '…', '—']), "{s:?}: {words}");
            assert!(!words.replace("……", "").contains('…'), "{s:?}: {words}");
            assert!(!reply.contains(['。', '！', '？', '…', '，', '、']), "{s:?}: {reply}");
        }
    }

    /// No master and servant, no blame, no begging, no advice, no talk of bodies; no other ducks, no dishes made of
    /// them; and never bread. Nor is it yellow: it is as white as rice cake. Pebbles are what another bird collects.
    fn minds_its_manners(t: &str) -> bool {
        const NEVER: &[&str] = &[
            "主人", "宝宝", "宝子", "亲亲", "丫头", "怎么才", "不要我", "不理我", "别走", "都怪", "怪你", "求求", "求你", "对不起",
            "抑郁", "加油", "开心点", "想开点", "振作", "坚强", "应该早", "你应该", "必须", "熬夜", "还不睡", "快去睡", "早点睡",
            "胖", "瘦", "减肥", "丑", "死", "病", "黄", "鸭头", "鸭脖", "烤鸭", "点鸭", "叫鸭", "做鸭", "冲鸭", "咕嘎", "咕咕", "噶", "面包",
            "石子", "圆石",
        ];
        // "不怪你" is a kind word.
        let t = t.replace("不怪你", "");
        // Without "a sound" after it, "嘎了" means something sad.
        !NEVER.iter().any(|w| t.contains(w)) && !t.replace("嘎了一声", "").contains("嘎了")
    }

    #[test]
    fn it_minds_its_manners() {
        for (s, words, reply) in all() {
            assert!(minds_its_manners(words) && minds_its_manners(reply), "{s:?}: {words} {reply}");
        }
        for t in crate::acts::sign::TEXTS {
            assert!(minds_its_manners(t), "on its sign: {t}");
        }
    }

    #[test]
    fn buttons_are_where_they_do_something() {
        for (s, words, reply) in all() {
            if then(s).is_some() || s == Say::AskAutostart {
                assert!(!reply.is_empty(), "{s:?}: {words}");
            }
            if PAPER.contains(&s) || PINCHED.contains(&s) {
                assert!(reply.is_empty(), "{s:?}: {words}");
            }
        }
    }

    #[test]
    fn the_first_letter_comes_once() {
        let (first, n) = (nth(Say::Note, 0), lines(Say::Note).len());
        assert!(first.0.starts_with("第一次"));
        assert!((1..99).all(|i| nth(Say::Note, i) != first));
        assert_eq!((1..n).map(|i| nth(Say::Note, i)).collect::<Vec<_>>(), lines(Say::Note)[1..]);
        // A number out of a broken file.
        nth(Say::Gift, usize::MAX);
    }

    #[test]
    fn its_diary_counts() {
        let (mut b, mut bags, mut rng) = (Bubble::default(), Bags::default(), Rng::new(1));
        for n in [1, 17, 1000].repeat(lines(Say::Diary).len()) {
            tell_diary(n, &mut b, &mut bags, &mut rng);
            assert!(b.words().is_some_and(|w| w.contains(&n.to_string()) && !w.contains('%')), "{:?}", b.words());
        }
        tell_diary(0, &mut b, &mut bags, &mut rng);
        assert!(lines(Say::DiaryNone).iter().any(|l| Some(l.0) == b.words()), "{:?}", b.words());
    }

    #[test]
    fn days_are_counted_from_midnight_to_midnight() {
        // Hatched ten minutes before midnight.
        let born = NOON.unix + (11.0 * 60.0 + 50.0) * 60.0;
        let at = |day: i32, hours: f64| days(born, NOON.later(day as f64 * DAY + hours * 3600.0));
        assert_eq!([at(5, 11.9), at(6, -11.9), at(6, 11.9), at(7, -11.9)], [None, Some(7), Some(7), None]);
        assert_eq!((0..1200).filter_map(|d| at(d, 0.0)).collect::<Vec<_>>(), [7, 30, 100, 200, 365, 730, 1095]);
        // Still in the egg; the clock set back to before it hatched.
        assert_eq!([days(0.0, NOON), days(born, NOON), days(f64::MAX, NOON)], [None; 3]);

        let (mut b, mut bags, mut rng) = (Bubble::default(), Bags::default(), Rng::new(1));
        for _ in lines(Say::Days) {
            tell_days(365, &mut b, &mut bags, &mut rng);
            assert!(b.words().is_some_and(|w| w.contains("365") && !w.contains('%')), "{:?}", b.words());
        }
    }

    #[test]
    fn it_tells_the_time_with_the_sign_in_words() {
        let (mut b, mut bags, mut rng) = (Bubble::default(), Bags::default(), Rng::new(1));
        for (minutes, time) in [(11, "11分钟"), (59, "59分钟"), (60, "1小时"), (80, "1个半小时"), (119, "2小时"), (640, "10个半小时")] {
            let mut said = Vec::new();
            for _ in lines(Say::Held) {
                tell_held(minutes, &mut b, &mut bags, &mut rng);
                said.push(b.words().unwrap_or_default().to_string());
            }
            assert!(said.iter().all(|w| !w.contains('%') && w.chars().count() <= 16), "{said:?}");
            assert_eq!(said.iter().filter(|w| w.contains(time)).count(), 4, "{said:?}");
        }
    }

    #[test]
    fn festivals_keep_to_the_moon() {
        let day = |i: u32| NOON.later(i as f64 * DAY);
        // From 2026 until well into 2041, of which only the first day is known.
        let mut found: Vec<(u32, Say)> = (0..5600).filter_map(|i| festival(day(i)).map(|s| (i, s))).collect();
        found.retain(|f| !matches!(f.1, Say::SpringStarts | Say::YearsEnd));
        assert_eq!(found.len(), 15 * 7 + 1);
        for year in found.chunks_exact(7) {
            let what: Vec<Say> = year.iter().map(|f| f.1).collect();
            assert_eq!(what, [Say::NewYear, Say::Spring, Say::Spring, Say::Spring, Say::Spring, Say::DragonBoat, Say::MidAutumn]);
            assert_eq!(year[4].0 - year[1].0, 3);
            // The first, the fifth and the fifteenth day after a new moon. (On the average; the real one keeps to
            // that within a day.)
            for (i, _) in [(year[2].0, 0), (year[5].0 - 4, 5), (year[6].0 - 14, 15)] {
                let age = (day(i).unix / DAY - 10_962.597_66).rem_euclid(29.530_588_86);
                assert!(age.min(29.530_588_86 - age) < 1.0, "{:?}: {age}", day(i));
            }
        }
        // In 2027 and 2030 other calendars are a day off, too little for the moon above to tell.
        let first = |year: usize| (day(found[year * 7 + 2].0).month, day(found[year * 7 + 2].0).day);
        assert_eq!([first(1), first(4)], [(2, 6), (2, 3)]);
        // By the calendar on people's own wall, from its first minute to its last.
        let eve = Now { unix: 1_771_200_000.0, hour: 0, minute: 0, month: 2, day: 16, weekday: 1 };
        assert_eq!([eve.later(-60.0), eve, eve.later(4.0 * DAY - 60.0), eve.later(4.0 * DAY)].map(festival), [None, Some(Say::Spring), Some(Say::Spring), None]);
    }

    /// Where the sun stands on its way through the year, in degrees; right to a quarter of an hour. (The short formula
    /// of Meeus, "Astronomical Algorithms", chapter 25.)
    fn sun(now: Now) -> f64 {
        let t = (now.unix / DAY - 10_957.5) / 36_525.0;
        let m = (357.529_11 + 35_999.050_29 * t).to_radians();
        let center = 1.914_602 * m.sin() + 0.019_993 * (2.0 * m).sin() + 0.000_289 * (3.0 * m).sin();
        let node = (125.04 - 1_934.136 * t).to_radians();
        (280.466_46 + 36_000.769_83 * t + center - 0.005_69 - 0.004_78 * node.sin()).rem_euclid(360.0)
    }

    #[test]
    fn spring_starts_with_the_sun() {
        // The day it comes to 315 degrees, from 2026 to 2040, unless the lunar new year is being kept that day.
        let mut days = Vec::new();
        for i in 0..5479 {
            let day = NOON.later(i as f64 * DAY);
            let (starts, what) = (sun(day.later(-DAY / 2.0)) < 315.0 && sun(day.later(DAY / 2.0)) >= 315.0, festival(day));
            assert!(starts == (what == Some(Say::SpringStarts)) || starts && what == Some(Say::Spring), "{day:?}");
            days.extend(starts.then_some((day.month, day.day)));
        }
        // As in the tables of the Hong Kong Observatory.
        assert_eq!(days, [4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4].map(|d| (2, d)));
    }

    #[test]
    fn the_year_turns_at_midnight() {
        let midnights = (1..4000).map(|i| NOON.later((i as f64 - 0.5) * DAY));
        let firsts: Vec<Now> = midnights.filter(|m| (m.month, m.day) == (1, 1)).collect();
        // From 2027 on.
        assert_eq!(firsts.len(), 10);
        for first in firsts {
            let at = |minutes: f64| festival(first.later(minutes * 60.0));
            assert_eq!([-1441.0, -1440.0, -1.0, 0.0, 4.0].map(at), [None, Some(Say::YearsEnd), Some(Say::YearsEnd), Some(Say::Midnight), Some(Say::Midnight)]);
            assert_eq!([5.0, 1439.0, 1440.0].map(at), [Some(Say::NewYear), Some(Say::NewYear), None]);
        }
    }

    #[test]
    fn it_has_words_for_how_it_feels() {
        use Lately::*;
        let bands = [Band::Happy, Band::Calm, Band::Low, Band::Sad, Band::Gloom].map(|b| (b, false, None, 5));
        let films = ["butterfly", "book", "cocoa", "bubbles", "window", "snow", "flower", "flap", "upend", "rope"].map(Film);
        let states = [Fed, Played(false), Pinched, Home, Brooding, Signing, Asleep, Keen, Eating, Skipping, Catching, Balking, Retiring, Rising, Strolling];
        let deeds = (0..crate::acts::together::DEEDS.len()).map(Doing);
        let states = states.into_iter().chain(films).chain(deeds).map(|l| (Band::Calm, false, Some(l), 2));
        let mut said = HashSet::new();
        for (band, down, lately, least) in bands.into_iter().chain([(Band::Calm, true, None, 5)]).chain(states) {
            let at = |minutes: u32| feels(band, down, lately, NOON.later(minutes as f64 * 60.0));
            // The same for a quarter of an hour, then another one; and another one tomorrow at this time.
            assert!(at(14) == at(0) && at(15) != at(0) && at(1440) != at(0), "{band:?} {down} {lately:?}");
            let all: HashSet<&str> = (0..24).map(|i| at(15 * i)).collect();
            assert!(all.len() >= least, "{band:?} {down} {lately:?}");
            for t in all {
                assert!(t.chars().count() <= 14 && !t.ends_with('。') && minds_its_manners(t), "{t}");
                assert!(said.insert(t), "{t}");
            }
        }
        // Just fed, and as sad as before: people are to see what would help.
        for lately in [Fed, Played(false)] {
            assert_eq!(feels(Band::Gloom, false, Some(lately), NOON), feels(Band::Gloom, false, None, NOON));
        }
        assert_ne!(feels(Band::Gloom, false, Some(Brooding), NOON), feels(Band::Gloom, false, None, NOON));
        // It does something that has no words of its own: then it does not say that it stands about.
        for i in 0..48 {
            let t = feels(Band::Calm, i % 2 > 0, Some(Busy), NOON.later((i / 2) as f64 * 900.0));
            assert!(!["发呆", "没什么事", "在想", "想想算了"].iter().any(|w| t.contains(w)), "{t}");
            assert!(t.chars().count() <= 14 && !t.ends_with('。') && minds_its_manners(t), "{t}");
        }
    }

    /// What it says while they do something together stands where that is made (acts/together). The rules are the same.
    #[test]
    fn it_speaks_no_other_way_when_they_do_something_together() {
        let mut said: HashSet<&str> = all().map(|a| a.1).collect();
        for d in crate::acts::together::DEEDS {
            for (occasion, all) in d.says {
                assert!(occasion.strip_prefix(d.name).is_some_and(|o| o.starts_with('.')), "{occasion} of {}", d.name);
                assert!(all.len() >= 4, "{occasion}");
                for t in *all {
                    let words = t.replace('%', "1000");
                    assert!((1..=16).contains(&words.chars().count()) && t.matches('%').count() <= 1, "{occasion}: {t}");
                    assert!(!words.chars().any(|c| c.is_ascii() && !c.is_ascii_alphanumeric()) && minds_its_manners(t), "{occasion}: {t}");
                    assert!(t.ends_with(['。', '！', '？', '…', '—']) && !t.replace("……", "").contains('…'), "{occasion}: {t}");
                    assert!(said.insert(t), "{occasion}: {t}");
                }
            }
        }
    }

    /// And so does what belongs to its growing up (grow/mod.rs).
    #[test]
    fn it_speaks_no_other_way_when_it_grows() {
        let deeds = crate::acts::together::DEEDS.iter().flat_map(|d| d.says).flat_map(|s| s.1).copied();
        let mut said: HashSet<&str> = all().map(|a| a.1).chain(deeds).collect();
        for (occasion, all) in crate::grow::ALL_SAYS.iter().flat_map(|s| s.iter()) {
            assert!(all.len() >= 4, "{occasion}");
            for t in *all {
                // (One number may stand in it: four digits at most.)
                assert!(t.matches('%').count() <= 1, "{occasion}: {t}");
                let (long, words) = (t.replace('%', "3650").chars().count(), t.replace('%', ""));
                assert!((1..=16).contains(&long) && !words.chars().any(|c| c.is_ascii()) && minds_its_manners(&words), "{occasion}: {t}");
                assert!(t.ends_with(['。', '！', '？', '…', '—']) && !t.replace("……", "").contains('…'), "{occasion}: {t}");
                assert!(said.insert(t), "{occasion}: {t}");
            }
        }
    }

    /// What it says on its way into a game is followed at once by what it says when it is there.
    #[test]
    fn it_does_not_begin_twice_in_the_same_way() {
        let starts = |s: Say| lines(s).iter().map(|l| l.0.chars().take(2).collect::<String>());
        let there: HashSet<String> = starts(Say::RopeReady).chain(starts(Say::CatchReady)).collect();
        for way in [Say::Mouth, Say::Bargain, Say::Feet, Say::Deflates, Say::Yields, Say::Two] {
            assert!(starts(way).all(|s| !there.contains(&s)), "{:?}", lines(way));
        }
    }

    #[test]
    fn it_names_what_it_brings() {
        let names = crate::props::souvenir::NAMES;
        assert_eq!(lines(Say::Gift).len(), names.len());
        for (line, name) in lines(Say::Gift).iter().zip(names) {
            assert!(line.0.contains(name), "{name}: {}", line.0);
        }
    }
}
