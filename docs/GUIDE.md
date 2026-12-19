# Atlantis Native: player's guide

[Back to the README](../README.md)

## Getting the game files

Atlantis Native is a new engine: it does not include the game. The
pictures, videos, voices and music of *Atlantis: The Lost Tales*,
*Atlantis II*, *Atlantis III* and *Atlantis Evolution* belong to their publisher, so Atlantis
Native plays them from your own copy. It
only reads the files and never changes them; it never runs the game's
programs.

On its first start it looks for the game on your computer (the GOG.com
installation, a copy in a usual place) and offers it; otherwise it
explains what it needs and asks for the folder. It remembers the folder
in its [game library](#several-editions-the-game-library).

### From GOG.com

Install the game with GOG Galaxy or the offline installer, then choose
the folder it was installed to (for example
`C:\GOG Games\Atlantis The Lost Tales`). The installer itself (a
`setup_atlantis_...exe` file) is not enough: run it first. On macOS,
choose the game's app: Atlantis Native looks inside it.

### From the CD

The CD release spreads its files over four discs, one archive each:
`BIGCD1.BIG` on disc 1, `BIGCD2.BIG` on disc 2, and so on. Make a folder
and copy into it:

- `atlantis.exe` from disc 1;
- `BIGCD1.BIG`, `BIGCD2.BIG`, `BIGCD3.BIG` and `BIGCD4.BIG`, one from
  each disc.

Then choose that folder. A folder the CD's installer made
(`C:\Cryo\Atlantis`, for example) is not enough on its own: the
original game reads the archives from the disc, so copy them into it.

Simpler: put disc 1 in the drive when Atlantis Native starts for the
first time (or choose the drive in the folder picker). It offers to copy
the game from the four discs itself: it asks for each disc in turn and
copies its files (about 2.3 GB in all, a minute or two per disc) into
the `game-files` folder of its per-user folder, then plays from there
without the discs. A copy cut short goes on where it stopped.

### From images of the CDs

Atlantis Native reads the game straight from images of its four CDs:
put the images in one folder and choose it (the image file names do not
matter). It reads `.iso` images, raw `.bin` images (with or without
their `.cue`, as Redump's), `.img`, `.mdf` and Nero `.nrg` images.
Compressed images (`.zip`, `.7z`, `.chd`) must be extracted first.

### From the DVD

Cryo's DVD-ROM of 1998 holds the game in eight languages on one
double-sided disc: German, English, French and Dutch on side A, Spanish,
Italian, Swedish and Japanese on side B. Give Atlantis Native the DVD
drive, a copy of a side (the folder holding its `FACE_A` or `FACE_B`
folder), or the images of the sides (`.iso` files; both in one folder
for all eight languages). Each language found is its own edition in the
[game library](#several-editions-the-game-library), *Atlantis: The Lost
Tales, DVD, Swedish (1998 build)*: choose the one to play there. A
language of the side that is not in the drive says so (*on the other
side of the DVD*): turn the disc over. The web version takes the drive
or a copy of a side, then asks for the language (it reads no disc
image). The DVD-Video "making of" on each side is not part of the game.

The Japanese version has Japanese subtitles over English voices and
English menus. Its subtitles are drawn with MS PGothic, the font its
program asks Windows for, when you have `msgothic.ttc`: put it in the
game folder (a copy of side B's `FACE_B/JAP`, or beside the images), or
have it among your system's fonts (every Japanese Windows and Microsoft
Office have it); otherwise with the bundled Noto Sans JP (the web version
downloads it for this version only). The options menu's SUBTITLES button
has three states there, JAPANESE, ENGLISH and NONE: each click moves to the
next one, the English subtitles being those of the English version. The
Japanese program starts by playing the logo films of its publishers, Gaga
and Spike, which the DVD does not hold: as on the DVD, two "Fichier
introuvable" (file not found) boxes show before the Cryo logo; **OK** (or
Enter) closes each, Escape does not (as in the original). The bug fix
**Japanese: the two missing logo films** skips them.

The *Perfect Edition* (Tgames' 2018 package of the DVD's English
version): choose its installation folder.

### Supported editions

The English CD (1997 and 2001 builds), the US English CD (Interplay,
August 1997), the French CD (May and August
1997), the German CD (May and August 1997), the Dutch and Swedish CDs (June
1997), the Spanish CD (August 1997), the Italian CD (July 1997), the Czech
CD (Bohemia Interactive, 2000, and its GAME4U Speciál 2 re-issue, 2001;
copied or as images), the Brazilian Portuguese CD (*Atlantis: A Lenda
Perdida*, MSD Multimídia, 1997; copied or as images), the Polish CD
(*Atlantis: Zapomniane opowieści*, IPS Computer Group, November 1997;
copied or as images), the CD with Cryo's patch 1.01 (over the English, French, German, Dutch,
Swedish, Spanish or Italian CD), the GOG.com release in
English, French, German, Spanish and Italian, the first game of the Italian
*Atlantis Collection* DVD (2014; its installed folder), the Traditional
Chinese CD (1998) and the Simplified Chinese CD (1999), copied or as
images, Cryo's DVD (1998: English, French, German, Dutch, Spanish,
Italian, Swedish and Japanese; the drive, a copy of a side or the images
of the sides) and the Perfect Edition. For Atlantis II: the French CD (version
1.00), a CD installation with the official
patch 1.01, the North American CD (*Beyond Atlantis*, DreamCatcher, 2000),
the German CD (1999, also in *Die Legende Atlantis I & II*), the Spanish
CD (1999, Friendware), the Swedish CD (1999, IQ Media Nordic), the Polish
CD (1999), the Czech CD (2000, Bohemia Interactive, also the 2002 *GAME4U
Speciál 3*), the Traditional Chinese and English CDs of the Taiwanese
release (亞特蘭提斯2, Interwise, 2000), the GOG.com edition and the Italian *Atlantis Collection* DVD (see
[Atlantis II](#atlantis-ii)). For Atlantis III: GOG.com's release in
English, French, German or Spanish, the French CD (2001, three CDs), the
North American CD (*Beyond Atlantis II*, DreamCatcher, 2001, three CDs), the
Portuguese CD (*O Novo Mundo*, Playgames, 2002, three CDs), the Swedish
CD (*Den nya världen*, Toptronics, 2002, three CDs), the Taiwanese CD
(亞特蘭提斯Ⅲ 失落的帝國, Interwise, 2002, three CDs, Traditional Chinese),
the Chinese CD (亚特兰蒂斯3 新世界, 2002, three CDs, Simplified Chinese),
the Czech CD (GAME4U Speciál 10, 2003, three CDs) and
the Italian *Atlantis Collection* DVD (installed);
other editions are unknown and untested (see [Atlantis III](#atlantis-iii)). For Atlantis Evolution:
GOG.com's release, in English, French, German, Italian and Spanish,
the 2004 CD (English, in progress), the Italian *Atlantis Collection*
DVD's 2004 program (installed, with the English CD's second disc) and
the Czech *Level* DVD's (installed) (see
[Atlantis Evolution](#atlantis-evolution)). For The Secrets of Atlantis:
the French DVD (2006) and the international DVD (English, German,
Italian, Spanish), their drive, files, image or installation, the
North-American CDs (2007) and the Italian *Atlantis Collection* DVD
(installed) (see [The Secrets of Atlantis](#the-secrets-of-atlantis)).
How far each edition is checked: see the README's
[Progress by edition](../README.md#progress-by-edition).
The editions the project is looking for, and how their owners can help,
are listed in [Wanted editions](WANTED.md).
Another edition of the first game is
refused with the size of its `atlantis.exe`, and the message offers to
report it in one click: **Report it on GitHub** opens a new issue on the
project's page in your browser, filled in with the identifiers of the
files (the size, date and checksums of `atlantis.exe`, the size and
checksum of the start of each `BIGCD` archive, the names of the files in
the folder; never the folder's path). Add where your copy comes from and
submit it: nothing is sent before. The web build shows the same report
as a link.

### When the folder is refused

The message says what is wrong and what to do:

| Message | What to do |
|---|---|
| holds the game, but not all of it | copy the `BIGCD` files it lists, from the discs it names |
| holds atlantis.exe but none of the game's archives | copy `BIGCD1.BIG` to `BIGCD4.BIG` from the four discs |
| holds game archives but not atlantis.exe | copy `atlantis.exe` from disc 1 |
| holds disc images that Atlantis Native cannot read | extract compressed images, or copy the files out of them |
| the disc images hold the game, but not all of its four discs | add the images of the discs it lists |
| holds the GOG.com installer | run the installer, then choose the installed folder |
| holds an atlantis.exe that Atlantis Native does not know | an edition not supported yet (see above) |
| does not hold Atlantis: The Lost Tales | choose the folder that holds `atlantis.exe` |
| holds Atlantis II but none of its discs | put the images of its four CDs (or copies of the CDs) in the folder or a folder inside it |
| holds Atlantis II's discs, not the installed game | choose the folder where Atlantis II is installed (with `atlantis2.exe`), the discs put in it |
| (web) Atlantis II needs its four discs, and CD *n* is not among the chosen files | copy that CD into the installed game's folder or a folder inside it, and choose the folder again |
| holds an Atlantis III program that Atlantis Native does not know | an edition not supported yet: report its size and MD5 on GitHub |
| does not hold Atlantis III | choose GOG.com's installation folder, the one with `Game.exe` and `Datas`, the French CD's, the one with `Atlantis3.exe` and `Datas`, or the North American CD's, the one with `Beyond Atlantis 2.exe` and `Datas` |
| holds Atlantis III's CD release, but none of its discs | put the images (`.iso`) or copies of the three CDs in the installed game's folder or in a folder inside it (in the browser: copies only, inside it or beside it in the folder you pick) |
| holds Cryo's DVD | choose the language in the game library (each language found is listed), or the folder holding `FACE_A` or `FACE_B`, the drive, or the folder of the sides' images |
| this version is on the other side of the DVD | turn the disc over (the side it names), or put the images of both sides in one folder |
| holds a language of Cryo's DVD without the folders its side shares | copy the whole side (the folder holding `FACE_A` or `FACE_B`) |

Choosing the folder above the game's works too: Atlantis Native looks a
few levels down for `atlantis.exe` (or Atlantis II's `atlantis2.exe` or
`Game.exe`, or Atlantis III's `Game.exe` or `Atlantis3.exe` beside
`Datas`).

## Several editions: the game library

Atlantis Native keeps a list of the game folders you have played: the
game library, for the five games, Atlantis: The Lost Tales,
[Atlantis II](#atlantis-ii), [Atlantis III](#atlantis-iii),
[Atlantis Evolution](#atlantis-evolution) and
[The Secrets of Atlantis](#the-secrets-of-atlantis). With one game in it, the game starts at
once, as before. With two or more (the GOG.com release and the CD, the
English and the French CD, the first game and Atlantis II...), the
program opens on the library's screen to choose the one to play, the
last played selected. Each game is shown as its name and edition,
*Atlantis: The Lost Tales, GOG.com, French (1999 build)*, *Atlantis: The
Lost Tales, CD, English (May 1997 build)* (with *from disc images* when
it is read from images of the CDs), *Atlantis II, GOG.com, French (patch
1.01)*, *Atlantis II, French CD (1999)*, *Atlantis III, GOG.com,
German*, *Atlantis III, CD, French*, *Atlantis III, CD, English
(DreamCatcher, 2001)*, *Atlantis III, Portuguese CD, Portuguese
(Playgames, 2002)*, *Atlantis III, Swedish CD, Swedish (Toptronics,
2002)*, *Atlantis III, Taiwanese CD, Traditional Chinese (Interwise,
2002)*, *Atlantis III, Chinese CD, Simplified Chinese (2002)*, *Atlantis III, Czech CD, Czech (GAME4U Speciál 10, 2003)*,
*Atlantis III, Atlantis Collection, Italian*, *Atlantis Evolution,
GOG.com, English* or *Atlantis Evolution (2004), CD, English* or
*Atlantis Evolution (2004), Atlantis Collection, Italian* (the original
2004 program, in progress: see
[The 2004 CD](#the-2004-cd-in-progress)) or *The Secrets of Atlantis :
L'Héritage sacré (2006), DVD image, French*, and its folder: the
game's name in gold capitals, the edition beside it (why the folder does
not open, in red, when it does not). The screen has the look of the web
version's page, and its text and ornaments are drawn at the window's
resolution, so they stay smooth in a large window or in full screen.

| Action | Mouse | Keyboard |
|---|---|---|
| Choose a game | click it | Up / Down |
| Play it | double-click it, or **Play** | Enter |
| Add a game folder | **Add a game folder...** (the folder picker) | A |
| Find the installations on this computer | **Find installations** | F |
| Take a game off the list (no file is deleted) | **Remove** | Delete |
| Copy The Secrets of Atlantis's DVD to this computer | **Copy to this computer**, under the selected game's name | C |
| Quit | **Quit** | Escape |

**Find installations** looks where the first start looks (GOG.com's
installations of the four games, the usual places, the mounted discs and
disc images, the copy made from the discs), adds the games not listed
yet and says how many it found. The first start looks in the usual
places only (not the drives) and keeps the first folder of each game
that opens: one game found is offered to play at once, as before (a
second copy of the same game is not offered: add it from the library);
two games or more found are offered to the library, whose screen then
shows them. **Add a game folder...** takes the folder of any of the
games, or a folder above it (a few levels up); when that folder holds
more than one game, it asks which of the first two found to add (choose
the folder again for the other, or use **Find installations**). Cryo's DVD adds each of its languages found,
each its own edition (*Atlantis: The Lost Tales, DVD, German (1998
build)*, with *from disc images* for the images of its sides); a
language whose side is not in the drive is shown *not found*, with the
side to turn the disc to. A folder of CD images is the first game's when
one of its images is (images of both games' discs side by side
included); the images of Atlantis Evolution's 2004 CDs are not a game
(they hold its installer), and the search goes on in the folders below
them. A folder that no longer holds the game (moved, renamed,
on a drive not plugged in) is shown in red as *not found*: **Locate...**
(in place of Play) asks where it is now, or remove it.

**Copy to this computer** shows under *The Secrets of Atlantis* when it
is read from its DVD, a copy of the DVD's files elsewhere, or the DVD's
image: it copies the disc's files the game needs (`DATAS.cab`, the
languages' cabinets, `DATAS_french.cab` or the international DVD's four,
and the program, which tells the edition; about 1.4 GB, 1.7 GB for the
international DVD) to `atlantis5/disc/` in the
[data folder](#where-the-files-live), then the entry plays from there,
as *The Secrets of Atlantis : L'Héritage sacré (2006), DVD, copied to
this computer, French*, without the disc (each language's entry of the
international DVD moves to the copy). The free room is checked
first; the progress is shown under the buttons, and Escape cancels
(the files copied whole are kept: the next copy goes on from there).
While it copies, the screen takes no other action. Deleting the
`atlantis5/disc` folder removes the copy (its library entry is then
shown *not found*).

To open the library's screen with one game in it: hold **Shift** while
the program starts (or press it in the first two seconds of the game's
window, where the system cannot tell before: Linux), or start it with
`--launcher`; this works with any of the games. While you play, the last
entry of the options menu (F10), **Game library...**, stops the game
and goes back to the screen to play another edition (the progress
since the last checkpoint is not kept, as when quitting); Atlantis II's
options menu (F10 or O) has the same entry when it was started from the
library (not when its folder was given on the command line); Atlantis
III has no such menu (see [Atlantis III](#atlantis-iii)). The settings,
players and checkpoints are kept per build of the game (see
[Players, checkpoints and settings](#players-checkpoints-and-settings)).

The list is the file `games.txt` in the per-user folder, one game folder
per line (of any of the games: which one is told from the folder's files),
the last played first; it can be edited by hand while the program is
closed. (Earlier versions kept one folder in
`game-folder.txt`: it is taken over.) A game folder given on the command
line is played without the library and not added to it.

## The support screen

Now and then, at start-up, before the game library or the game, a small
screen thanks you for playing, with links to the project's
[Buy Me a Coffee](https://buymeacoffee.com/ripleyxlr8) page and its
[GitHub page](https://github.com/ripleyXLR8/atlantis-native) (a star
there helps too). **Let's play!**, Escape or Enter goes on to the game;
opening a link keeps the screen open. Tab or Left / Right choose a button
or the checkbox, Space ticks it.

It shows rarely: never on the first launch, only once the program has
been started at least 3 times and games have run for 2 hours in all (the
time in the F10 menu does not count), and then at most once every 7
days. A run started with a game folder or a testing option (`--headless`,
`--puzzle`, `--new-game`, `--support-screen`) neither shows it nor
counts: its launch and its play time are left out. Nor does it show in
the web build.

To turn it off for good, tick **Don't show this again** before closing
it, or set `never = on` in `support.ini` in the per-user folder (see
[Players, checkpoints and settings](#players-checkpoints-and-settings));
the file also holds the counts it goes by (`launches`, `played_seconds`,
`last_shown`). `atlantis-native --support-screen` shows it at once,
whatever the counts say.

## The web version

The web page, **https://ripleyxlr8.github.io/atlantis-native/** (or the
`atlantis-native-web.zip` of the nightly release, served over HTTP),
plays the games in Chrome, Edge, Firefox or Safari on a computer
with a mouse and a keyboard. Atlantis II has been tried in Edge, Chrome
and Firefox. Atlantis III (GOG.com and the French CD) and Atlantis
Evolution (GOG.com and the 2004 CD) have been tried in Firefox from the
start page through a new game's film and first scene to a save and its
load, and in Edge (a Chromium browser, as Chrome is). No game has been
tried in Safari yet. Atlantis Evolution needs WebGL 2 for its full
speed. **Choose your game folder** and pick the
folder of your game; the browser asks to confirm that the page may read
it. The
files stay where they are: the page reads them inside the browser, a
part at a time when the game needs it (Atlantis II's 2.4 GB are never
loaded whole), and sends nothing anywhere. A browser does not let a page
keep a folder: choose it again at each visit (there is no game library);
the players, saves and settings are kept in the browser.

What to pick:

- *Atlantis: The Lost Tales*: as for the desktop, the GOG.com folder, a
  folder holding `atlantis.exe` and the four `BIGCD` archives, the folder
  holding the images of the four CDs (`.iso`, `.bin`, `.img`, `.mdf` or
  `.nrg`; or a folder above it: the images of the first folder holding
  some are taken), or Cryo's DVD (the drive, a copy of a side, or the
  folder of the sides' images; then the language). The CD images can
  also be picked themselves: *or choose the CD image files* under the
  folder button (select the four). The images are read a part at a
  time, never whole; `.cue` and `.mds` files are not needed.
- *Atlantis II*, GOG.com or the Italian *Atlantis Collection*: the
  installation folder (the one holding `Game.exe` and `DATAS_A2`).
- *Atlantis II*, CD (the French CD, also patched to 1.01, the North
  American *Beyond Atlantis*, the German, Spanish, Swedish, Polish, Czech or
  Taiwanese CD): the folder of the
  installed game (the one holding `atlantis2.exe`, `wam`, `scenar`...),
  with the images of the four CDs (`.iso`, `.bin`, `.img`, `.mdf` or
  `.nrg`) in it or in a folder inside it, or copies of the CDs (for
  example folders `CD1` to `CD4`, each holding the disc's `DATAS_A2`
  folder: copy the whole disc, or at least its `DATAS_A2`). The images or
  copies may also sit beside the installed folder: then pick the folder
  holding both (for example `Atlantis 2` and `ISO` side by side). The
  images are read a part at a time, as on the desktop; the four discs
  are needed at once (no disc can be added while the game runs).
- *Atlantis III*, GOG.com (English, French, German or Spanish) or the
  Italian *Atlantis Collection*: the installation folder (the one
  holding `Game.exe` and `Datas`).
- *Atlantis III*, the French, North American (*Beyond Atlantis II*),
  Portuguese, Swedish, Taiwanese, Chinese or Czech CD (2001 to 2003, three CDs): the folder of the installed game (the
  one holding `Atlantis3.exe`, or `Beyond Atlantis 2.exe`, and `Datas`), with the
  images of the three CDs (`.iso`, `.bin`, `.img`, `.mdf` or `.nrg`) in
  it or in a folder inside it, or copies of the CDs (for example folders
  `CD1` to `CD3`, each holding the disc's `Datas` folder and its
  `Atlantis3.cd1` (`cd2`, `cd3`) file: copy the whole disc). The images
  or copies may also sit beside the installed folder: then pick the
  folder holding both. The images are read a part at a time; the discs
  are taken as on the desktop (the one the game asks for, at once).
- *Atlantis III*, every edition: its saves and `Atlantis3.cfg` are
  kept in the browser under `atlantis-native/atlantis3/`; its controls
  are the desktop's (see [Atlantis III](#atlantis-iii)): a click takes
  the mouse, Escape lets it go first.
- *Atlantis Evolution*, GOG.com (English, French, German, Italian or
  Spanish): the installation folder (the one holding
  `Atlantis Evolution.exe` and `3D`). The language is the
  installation's; `?lang=` after the page's address chooses another
  (`en`, `fr`, `de`, `it`, `es`).
- *Atlantis Evolution*, the 2004 CD (in progress): the folder its
  installer filled (the one holding `Atlantis Evolution.exe` and `cd0`
  to `cd4`, about 4 GB, read a part at a time). Its saves and
  `Atlantis4.cfg` are kept in the browser under
  `atlantis-native/atlantis-evolution-2004/`; its controls are the
  desktop's (see [The 2004 CD](#the-2004-cd-in-progress)). The Italian
  *Atlantis Collection*'s install is taken the same way once the English
  CD's `cd2` folder is copied into it.
- *The Secrets of Atlantis*, the French or the international DVD: the DVD's image (an
  `.iso`: pick it with *or choose the CD image files* under the folder
  button, or pick the folder holding it), the DVD drive or a copy of the
  disc (the folder holding `DATAS.cab` and `DATAS_french.cab`, or
  `datas.cab` and the international DVD's four `datas_<language>.cab`), or the
  folder where the game is installed (the one holding `Datas`; the
  Italian *Atlantis Collection*'s install too). The
  international DVD asks for the language to play (or `?lang=de`, `en`,
  `es` or `it` after the page's address chooses it). The
  image is read a part at a time, never whole. The browser cannot keep
  the desktop's index of the cabinets (see
  [Starting from the DVD](#the-secrets-of-atlantis)): each start from
  the DVD reads about 450 MB of it before the logos (a bar on a black
  screen; about 18 s in Edge from an image on a hard disk), and while
  the game runs the page reads the rest of the cabinets a little every
  frame, so that a place deep in them is quick once that is done; until
  then the first visit of such a place may stop the page for a moment.
  Its saves are kept in the browser under `atlantis-native/atlantis5/`
  (about 190 KB each: the browser's storage of a site, about 5 MB,
  holds some twenty). Its controls are the desktop's (see
  [The Secrets of Atlantis](#the-secrets-of-atlantis)): a click in play
  takes the mouse, a menu lets it go.
- A folder holding more than one game: the page asks which one to play.

The sound starts with the first click or key (browsers allow sound only
after one); until then the game goes on silently at its pace. The games
keep the desktop's pace whatever the screen's refresh rate (30 Hz under
a power saver, 144 Hz on a fast screen), and stop, silent, while the
page is hidden (another tab, the browser minimised); they go on where
they were when it is shown again.

The mouse turns the view once the browser has given the game the
pointer (its pointer lock): in the first game and Atlantis III after a
click, in Atlantis II as the game leaves its menus (or, if the browser
asks for a click, the next one, which then only takes it, with the
interface conveniences on). The motion is the mouse's own where the
browser allows it (Chrome and Edge: no pointer acceleration), and the
same in every browser whatever the screen's scale; Firefox and Safari
still apply the system's pointer speed and acceleration. Escape is the
browser's own key for letting the pointer go: outside full screen the
first Escape may only do that (press it again for the game's menu or to
skip a talking head; in Atlantis II the next click takes the pointer
back without acting). In full screen Chrome and Edge give Escape to the
game, as on the desktop (hold Escape to leave full screen; F or F11 also
do). Where the lock is refused, clicks act at once and the arrow keys
turn the view. F or F11 (or the page's **Full screen** button) switches
full screen; F10 or O opens the options menu, with the HD mode,
widescreen and the bug fixes, as on the desktop.

Other differences of the browser:

- Atlantis II and III read a cinematic a part at a time as it plays,
  the next part in the background, so that starting a film no longer
  stops the page (it took 0.2 s for a 17 MB film, 0.4 s for a 34 MB
  one; now about 7 ms) nor breaks off the sound. Other large files are
  still read in one go:
  Atlantis III's music of a place (about 10 MB, a tenth of a second)
  as the place starts, where the sound can break off for a moment.
- Atlantis II goes on while the page is shown without the focus (the
  page's own buttons take it); it stops only while the page is hidden.
  Its `atlant2.cfg` is written within two seconds of a change, and
  closing the tab does not write the mandala's solution log (a page has
  no exit); full screen from F11 or Alt+Enter is not stored in it.
- Atlantis III: Alt+Enter does not change `Atlantis3.cfg`'s full screen
  setting (the browser cannot open a page in full screen anyway); a
  pause of the page over a quarter of a second, a long file read
  included, is not counted as game time (the play time in the saves); a
  browser without WebGL 2 shows no picture; an unknown edition is
  reported without the desktop's help text.

In the HD mode the graphics card draws the panorama and composes the
picture (as for the first game), at most 1280 x 960 pixels, which it
enlarges to the window; Atlantis II's view is computed there in single
precision, so that about one pixel in a thousand differs by a level or
two from the desktop's. `atlantis-native/gpu-view` in the page's local
storage (the browser's developer tools) set to `off` draws everything on
the processor, `check` compares the two and logs the differences.

Atlantis II's original graphics keep the game's full pace on an ordinary
computer. Its HD mode asks more of the processor: in a dialog, a
computer about half as fast as a recent desktop runs the game somewhat
slower than it should; choose the original graphics in the options menu
(F10) there.

## Full screen

F, F11 or Alt+Enter switches full screen on and off (desktop and browser;
F not while a game menu takes typing, such as a player's name); the web
page also has a **Full screen** button at its top right.

On the desktop the first game opens the way you left it: the options
menu's **Start in full screen** (F10) opens its window in full screen
every time, and switching full screen while the game runs turns that
option on or off too: with F, F11 or Alt+Enter, and in other ways the
system reports to the port (macOS's green button or its View menu, a
Wayland compositor's own full screen on Linux; Windows and X11 report
only the port's own switches). It is kept in the game's `settings.ini`
with the other options (so it survives updates); a window already open
(the game library's screen) goes to full screen as the game starts.
`--fullscreen` opens in full screen whatever the option says, without
changing it. The browser lets a page go full screen only on a key or a
click, so the web build has no such option: press F or use the page's
button. Atlantis II keeps its own choice, as its original does (see
[Atlantis II](#atlantis-ii)).

## Looking around with the keyboard

In the panoramic view, the arrow keys turn (← →) and tilt (↑ ↓) the view,
as the original's F5 / F6 and F7 / F8 do. The arrow keys are the port's
addition: `arrow_keys = off` in `settings.ini`, or `--original`, leaves
F5 to F8 alone, as in the original. The same switch gives the LOAD
list its keys (Enter for OK, ↑ ↓ to choose a row), which the
original's list does not read.

## The options menu

F10 (or O, for a keyboard without function keys; not while a game menu
takes letters) opens the port's options menu, in the desktop and the web
builds; the game waits while it is open. Arrows and Enter (or the mouse)
change an entry; Escape, F10 or O close it. Its entries:

- **Graphics**: *Original* or *HD* (see [HD mode](TECHNICAL.md#hd-mode)),
  and with HD on its picture options (**Panorama filter**, **Panorama
  sharpening**, **Interface**, **Sharp subtitles**, **Widescreen**,
  **Video sides**).
- **Start in full screen** (on the desktop; *Off* by default): the window
  opens in full screen (see [Full screen](#full-screen)).
- **Fix original bugs**: *On* (every fix, the default), *Off* (none: as
  the original), or *Custom (n/N)* when some of the game's fixes are on
  and some off; Enter turns them all on, then all off (the game's fixes
  only: a switch the edition does not list keeps its value, for another
  edition that shares its settings).
- **Choose the bug fixes...**: opens a box of its own, in the same
  style, named after the game played, with *All on*, *All off (as the
  original)*, one switch per fix and *Back*; the foot of the box tells
  what the original does without the fix selected and where a player
  notices it. Arrows, Enter or a click change a fix; Escape (or a click
  outside the box) goes back to the options, F10 or O closes everything.
  The box lists only the fixes of the edition played. Those of every
  edition:
  - **Music: seamless loops**: the original streams the music through a
    ring its refills do not always keep ahead of, and stale fragments of
    sound are heard in it.
  - **Cinematics: the sound of the second**: when a cinematic's sound
    outlasts its film and another cinematic follows, the original lets
    the first sound end and plays the second film silent.
  - **Faces: the guards' coif, the pilot's scarf**: the original draws
    the overlay of these talking heads where the next copy of the
    picture erases it, so it is never seen.
  - **Inventory: icons left as the bar hides**: with the inventory bar
    scrolled, the original leaves rows of icons at the bottom of the
    screen as the bar slides away.
  - **Inventory: a new object's icon**: after a pick-up the original
    draws the new object's icon 7 pixels left of its slot until the bar
    next slides in.
  - **Menus: each its own click areas**: the original keeps one table of
    the menus' click areas for the whole session: the LOAD list's
    scrollbar knob, once hidden by a visit with 11 checkpoints or fewer,
    stays hidden, and on the May 1997 English and French CDs the ARE YOU
    SURE ? prompt loses its left ornament after the sound options.
  - **Players: OK on the fifth player**: with five players, OK on the
    fifth empties its name in the original, and that player can no
    longer be chosen.
  - **Snakes puzzle: the false first win**: on a first visit to the four
    snakes puzzle, the original takes the first piece carried to the
    screen's top left corner for the solution.
  - **Puzzles: Escape stays without effect**: Escape does nothing in a
    puzzle, but the original remembers it until the puzzle is left and
    its scripts have run: in the hexagon puzzle a right click no longer
    turns a piece, and the first line after the puzzle stops as soon as
    it starts (Muria's hint, the rat's meow, the narration after the
    crab). The fix makes Escape in a puzzle do nothing at all: since no
    puzzle reads it, ignoring it there changes nothing else (Escape
    still opens the menu in the view and skips the lines and videos it
    skips in the original).
  - **Game over: nothing after the picture**: when a timer ends the game
    (the guards reaching the throne room) or the in-game menu's LOAD or
    QUIT is chosen, the original still acts on what is under the
    pointer: a puzzle armed there opens after the game-over picture (the
    throne lock), and the picture then shows a second time; in the one
    room whose border answers "Nobody leaves", the soldier starts that
    line. The fix goes straight on to the reload, as after any other game
    over.

  Those of some editions:
  - **Hexagon puzzle: its pieces always there** (the 1997 and Chinese
    CDs, the DVD and the Perfect Edition): those builds place the hexagon puzzle's pieces only when the
    player comes holding the right object; the later builds always place
    them.
  - **Music: tracks copied one by one** (the May 1997 French CD): that
    build copies a music list to the disk all or nothing, on its first
    track, where the others copy each missing track.
  - **German: the sharp s in the LOAD list** (the games whose texts
    hold `ß`: the German CD, also with the patch 1.01 over it, and the
    DVD's German version): no
    sprite font of the game has `ß`; the original leaves a gap in the
    LOAD list's chapter names, the fix draws it as "ss".
  - **Dutch, German May: the credits and fonts of disc 1** (the games
    whose discs hold different copies of them: the Dutch CD, also with
    the patch 1.01 over it, and the May 1997 German CD): the original reads the
    credits, their fonts and the name fonts from the disc in the drive;
    the Dutch disc 2 holds an older revision of the credits text and
    name fonts, the German May discs 2 to 4 another credits font (its
    `b` 2 pixels to the right of disc 1's).
  - **Italian: the whole of OK and Annulla** (Italian CD and the DVD's
    Italian version): the original's
    click areas of the menu lines at a fixed place stop short of the
    drawn word, and the right ends of `OK` and `Annulla` do not answer.
  - **Chinese: the subtitle rows** (Simplified Chinese CD): the original
    may start a subtitle row in the middle of a character (after an
    ideographic space or a mark), and that row's characters come out
    wrong (72 rows in 50 lines).
  - **Chinese: the SUBTITLES button** (Chinese CDs): with SUBTITLES off
    the original reads that button's record one byte out of step, and its
    click area takes a wrong width and height.
  - **DVD: the subtitles' accented letters** (the DVD's Dutch and
    Swedish versions): their subtitles are the CDs' texts, written for
    the CDs' own font, but the DVD's program draws them through Windows:
    `„`, `†`, `”` and other signs stand in place of `ä`, `å`, `ö`, `é`...
    The fix shows the letters.
  - **Japanese: the two missing logo films** (the DVD's Japanese
    version): its program first plays the logos of its Japanese
    publishers, which the DVD does not hold, and shows a "file not
    found" box for each. The fix skips them silently.
- **Restored content** (off by default) and **Modern UI/UX** (off by
  default): see [Enhancements](TECHNICAL.md#enhancements).
- **Buy me a coffee...**, **Close** and, on the desktop, **Game
  library...**.

The choices are kept at once in `settings.ini` (see [Players,
checkpoints and settings](#players-checkpoints-and-settings)), one line
per fix. `--original` turns every fix and the other enhancements off for
that run only, the arrow keys' turn too, and starts with the subtitles
off: a change in the menu during such a run writes only what
it changed.

## Atlantis II

Atlantis II plays from its start to its end (Tibet, Ireland, China,
Yucatán with Xibalba, the space travel, Shamballa with its fireflies,
Atlantis with the octopus fight, the credits;
see [Atlantis II](TECHNICAL.md#atlantis-ii-in-progress)), on Windows,
macOS and Linux, and in the browser (see
[The web version](#the-web-version)). The
[game library](#several-editions-the-game-library) finds and opens it as
it does the first game: started without a folder, Atlantis Native looks
for GOG.com's installation (its entry in the Windows registry, and the
usual folders: `C:\GOG Games`, `C:\Program Files (x86)\GOG Galaxy\Games`,
`C:\Program Files\GOG Galaxy\Games`, `C:\Program Files (x86)\GOG.com`,
`C:\Cryo`; on Linux `~/GOG Games`, `~/Games` and Wine's `GOG Games`; on
macOS the Applications folders and `~/GOG Games`), in folders whose name
holds "atlantis" (*Atlantis 2*, *Atlantis II*, *Beyond Atlantis*...).
**Add a game folder...** takes its folder too:

- GOG.com: the installation folder (the one holding `Game.exe`, for
  example `C:\Program Files\GOG Galaxy\Games\Atlantis 2` or
  `C:\GOG Games\Atlantis 2`). It holds every disc, so no disc is asked
  for. GOG.com installs one program for its four languages (English,
  French, German, Spanish; the texts and voices are the data's), and
  each of them plays. Installations of GOG's older builds (2018, June
  2022) play too.
- CD: the folder of the installed game (the one holding `atlantis2.exe`,
  `wam`, `scenar`...), with the images of the four CDs (`.iso`, `.bin`,
  `.img`, `.mdf`, `.nrg`) or copies of the CDs in it or in a folder inside
  it (for example `Atlantis 2\CD\CD1.iso` to `CD4.iso`). The images are
  read as they are, under any name: ISO images (2048-byte sectors) or raw
  ones (2352-byte sectors, as the Internet Archive's
  `Cryo-AtlantisII-FrenchVersion-CD1of4.iso` to `CD4of4.iso` and Redump's
  `.bin` are); nothing needs converting. The library
  keeps one folder per game: put the discs there. (Without them the
  library shows the folder as *not found* and says what is missing.)

From the command line, give the game's folder, and with the CD the folder
of the CD images or copies of the CDs if they are not inside it:

    atlantis-native --discs /path/to/cd-images /path/to/Atlantis_2_Files
    atlantis-native "C:\Program Files\GOG Galaxy\Games\Atlantis 2"

GOG's edition is the game patched to version 1.01, and Atlantis Native
plays it as 1.01 does: the subtitles' lines further apart (they no
longer overlap) and broken after accented letters too, and no Alt+Enter
(F11 switches full screen with every version). A CD installation patched
to 1.01 (the patch's `atlantis2.exe` copied over the CD's) is played the
same way.

The North American CD (*Beyond Atlantis*, DreamCatcher, 2000, 4 CDs,
English) installs and opens as the French CD does: the installed folder
with the images or copies of its four CDs. Its program has 1.01's code, so
it plays as 1.01 too. Its intro starts with DreamCatcher's logo, and its
second film ends without the *Atlantis II* title: that is how the disc has
them.

The Polish CD (1999, 4 CDs, Polish) installs and opens as the French CD
does too: the installed folder with the images or copies of its four CDs.
Its program has 1.01's code, so it plays as 1.01. Its texts are drawn with
the Polish letters (ą ć ę ł ń ó ś ź ż), as on the Polish Windows the edition
was made for.

The German CD (1999, 4 CDs, German; the same discs are in the compilation
*Die Legende Atlantis I & II*, 2000) installs and opens as the French CD
does: the installed folder with the images or copies of its four CDs. Its
program is the French CD's version 1.00 inside a copy protection: Atlantis
Native recognises it and reads its tables but never runs it, and plays it
as the French CD, with the German texts and voices; films 19, 55 and 66
are in German too.

The Spanish CD (1999, 4 CDs, Spanish, distributed in Spain by Friendware)
installs and opens as the French CD does: the installed folder with the
images or copies of its four CDs (Alcohol 120% `.mdf` images are read as
they are). Its program is the Polish CD's inside a copy protection:
Atlantis Native recognises it and reads its tables but never runs it, and
plays it as the Polish CD, that is as version 1.01, with the Spanish texts
and voices; films 19, 55 and 66 are in Spanish too, and the intro starts
with Friendware's logo.

The Swedish CD (*Atlantis II: Legenden fortsätter…*, 1999, 4 CDs, Swedish,
published in Sweden by IQ Media Nordic) installs and opens as the French
CD does: the installed folder with the images or copies of its four CDs.
Its program is version 1.01's (the patch's file, built a few days
earlier), so it plays as 1.01, with the Swedish texts (å ä ö) and voices;
films 19, 55 and 66 are in Swedish too, and the intro starts with IQ
Media's logo.

The Czech CD (*Atlantis II*, 2000, 4 CDs, Czech, published by Bohemia
Interactive; re-issued in 2002 with the magazine *GAME4U Speciál 3*)
installs and opens as the French CD does: the installed folder with the
images or copies of its four CDs (the re-issue's raw `.bin` images are
read as they are). Its program is the North American CD's, so it plays as
that one, with the Czech texts (á č ď é ě í ň ř š ť ú ů ý ž, read in the
Central European code page as a Czech Windows does) and voices; films 19,
55 and 66 are in Czech too, and the intro starts with Bohemia
Interactive's logo.

The Taiwanese release (亞特蘭提斯2, Interwise, 2000, 4 CDs) has two disc
1s, each with its own installer: a Traditional Chinese one and an English
one; discs 2 to 4 serve both. Each installs and opens as the French CD
does: the installed folder with the images or copies of the four CDs.
When the folder holds both disc 1s, Atlantis Native uses the one whose
installer is in the language installed. The Traditional Chinese install
plays as version 1.01 with Chinese subtitles, menus and object names and
the English voices; the intro starts with Interwise's logo. Its texts
are drawn as a Traditional Chinese Windows draws them: the game asks for
a Japanese font it ships, which has no Chinese character set, so Windows
uses its own Chinese font, MingLiU. Put your `mingliu.ttc` (from a
Windows `Fonts` folder) in the installed folder to get those glyphs;
without it Atlantis Native draws the texts in Noto Serif TC, a font of
the same style it brings with it. The English install plays as the
Polish CD's program with English texts and voices.

The Italian *Atlantis Collection* (DVD, 2014) installs one folder as GOG.com's
does, Italian only: point Atlantis Native at it (no disc is needed). Its
`atlantis2.exe` is a launcher, which is passed over for `Game.exe`, version
1.01's code. The intro shows its second film twice, because the folder holds
that film under two names. Films 19, 55 and 66 play the tracks of the
collection's `DATAS_A2\APC\`, which sound Russian, with the bug fixes off (the
original's way); by default they play the Italian tracks installed beside the
voices.

The game opens in full screen, as the original does: its options file
`atlant2.cfg` says full screen until the choice is changed. F11 switches
between full screen and a window, and the choice is kept there for the
next start (`--fullscreen` opens in full screen whatever it says).

### Controls

| Input | In the game |
|---|---|
| Mouse (and the arrow keys, an option of the port) | turns the view; the cursor at the centre of the screen tells what is there |
| Left click | walks on (a move cursor), takes an object, uses the object in hand, opens a character's subjects; in a dialog, the next line; ends a film (a double click ends them all at start-up) |
| Right click | opens or closes the bag bar at the bottom (the mouse then moves a pointer over it; a click puts an object in the hand) |
| Escape | the game's menu (options, volumes, load and save, quit), and closes it; ends a dialog |
| F10 or O | the port's options menu (below); the game waits while it is open |
| F11 | full screen on and off, kept for the next start (the left Alt with Enter too with the CD's version 1.00, as in the original; version 1.01 removed it) |

Xibalba's canoe puzzle has a screen of its own, with a pointer: a left
click takes a river tile, lays it back or swaps it with the clicked
square's, and on the landing stage starts the canoe; a right click turns
the held or pointed tile a quarter; Escape leaves the puzzle. On the
spider's web the view turns as usual and a left click on a way moves
along it once the spiders stand still; with the feather in hand the click
lays it there, and a click on a spider (the cursor over it is a
character's) asks about it (or strikes it with the sword). In Atlantis
the centre shows a crosshair; in the octopus's
view, a tentacle that strikes is shot by a click on it, but only with
the sunken crystal in the bag (six shots a tentacle); a strike not shot
in time lands, crystal or not, and the blows wear the hero down.

In the game's menus the mouse moves the game's own pointer. As in the
original there are no named saves: the menu's disc saves in the next free
slot of the current player (99 each) and loads any of them.

### Options and the HD mode

F10 (or O) opens the port's options menu, the same as the
[first game's](#the-options-menu):
arrows and Enter (or the mouse) change an entry, Escape, F10 or O close
it. Its entries:

- **Graphics**: *Original* (the original's picture, scaled to the
  window) or *HD*: the panorama and the dialogs' 3D heads drawn at the
  window's resolution with the original's own projection (see
  [Atlantis II](TECHNICAL.md#atlantis-ii-in-progress), item HD mode);
  the subtitles, the menus' tooltips, the bag's names and the credits'
  texts drawn sharp from the game's font at that size, with the
  original's line breaks; the cursor, the bag bar, the menu pictures, the
  dialogs' filmed bodies and the videos are the original's 640x480
  pictures, smoothly enlarged (they cannot be made sharper). Off
  by default. The panorama is drawn finer as soon as the window's picture
  is wider than 640 pixels (in the window's default size, 1280x960, at
  twice the original's resolution), and the larger the window (or full
  screen, F11), the finer it is.
- With HD on: **Panorama filter** (Bicubic, sharper, or Bilinear),
  **Panorama sharpening**, **Interface** (Smooth or Pixels),
  **Sharp subtitles** (the subtitles and the menus' texts drawn at the
  window's resolution; on by default), **Widescreen** (in a window wider than 4:3 the panorama fills the
  sides too) and **Video sides** (black or blurred bars beside the
  videos in widescreen).
- **Screen**: the original's two screen sizes, 640 x 480 and 800 x 600
  (below); with the original graphics only.
- **Fix original bugs**: *On* (every fix, the default), *Off* (none:
  as the original), or *Custom (n/7)* when some are on and some off;
  Enter turns them all on, then all off.
- **Choose the bug fixes...**: opens a box of its own, in the same
  style, with *All on*, *All off (as the original)*, one switch per fix
  and *Back*; the foot of the box tells what the original does without
  the fix selected and where a player notices it. Arrows, Enter or a
  click change a fix; Escape (or a click outside the box) goes back to
  the options, F10 or O closes everything. The fixes:
  - **Music: every track heard to its end**: the original starts the
    next track about 6 seconds before the old one ends, so the last
    seconds of each piece of music are never heard.
  - **Music: an ended track starts again**: when a track ends with
    nothing to follow it, the original repeats its last 6 seconds over
    and over until another music starts; with the fix the track plays
    again from its start.
  - **Music: the rare missing mark (1 in 32768)**: once in 32768 random
    starts of a music, the original picks a place past the track's last
    mark and stops with a fatal error (it saves and quits); with the fix the
    track plays from its last place.
  - **Ireland: cross and ogham clicks**: a click on Brigid's cross or on
    an ogham stone works the puzzle and nothing else, where the original
    may take it for a click on another place's object: back to Tibet
    from the fourth stone in one chapter, the water's film from the
    ninth with the horse in another.
  - **800 x 600: subtitles over the films**: at 800 x 600 the French CD,
    the patch 1.01 and GOG.com's edition draw the subtitles of a dialog
    played over a film too late to be seen, so they never show; with the
    fix they do. DreamCatcher's CD and the Czech CD (the same program)
    draw them in time: they show them either way.
  - **Films: sound in the game's language**: three films (19, 55 and 66)
    read their sound from a folder that, on GOG.com, holds the English
    tracks whatever the language installed, and on the Italian collection
    tracks that are not the Italian ones (they sound Russian). The game's
    own tracks are installed beside the voices, unused; with the fix these
    films play them. Nothing changes on GOG.com in English or on the CDs,
    whose films already speak the game's language.
  - **Ireland: the wooden girl leaves the book**: once the goddess has
    spoken of the statue or of the poet, the girl of the book is freed,
    but the original still draws the wooden girl beside her; with the
    fix only the freed girl is there. Reported by Klaas Van den Broeck
    (@Klaasvdb), github.com/Klaasvdb/atlantis2-notes.
- **Arrow keys turn**: on by default, the arrow keys turn the view as
  the mouse does; off, as in the original, only the mouse turns it. On,
  the click that brings the window back to the front only takes the
  mouse back and does not act in the game.

The choices are kept at once in `settings.ini`, in the `atlantis2`
folder of the per-user data folder (`~/.local/share/atlantis-native/atlantis2`
on Linux, `%APPDATA%\atlantis-native\atlantis2` on Windows,
`~/Library/Application Support/atlantis-native/atlantis2` on macOS),
beside the saves (`save\ATL<player>_<slot>.SAV`, the original's files)
and the original's options file `atlant2.cfg`. `settings.ini` has one
line per fix (`fix_music_end`, `fix_music_restart`, `fix_music_mark`,
`fix_ireland_clicks`, `fix_film_subtitles`, `fix_film_language`,
`fix_wooden_girl`, each `on` or `off`); a `settings.ini` written by
an earlier version, with its single `minor_bug_fixes` line, is still
read: that line sets every fix. From the command line, `--hd` turns HD on and
`--widescreen` HD with widescreen, and `--original` turns every bug fix
and the arrow keys' turn off, for that run only; `--size 1920x1080` opens the window at that size,
for example `atlantis-native --widescreen --size 1920x1080
/path/to/Atlantis_2_Files`.

### The 800 x 600 screen

The original offers 640 x 480 and 800 x 600 on its options page (the
button beside the subtitles), and so does the port, as the original
does it: in the panorama the view is drawn with 800 x 600 pixels (the
same field of view, a finer picture; the bag bar shows 10 objects
instead of 8), while the films, the dialogs, the menus and the credits,
made for 640 x 480, are enlarged to 800 x 600 by the original's own
filter. Choose it with the options page's button, the port's options
menu (Screen) or `--resolution 800x600`; it is kept in `atlant2.cfg`. In
the HD mode the screen stays 640 x 480 (the HD picture is drawn from it):
the choice applies when HD is off.

## Atlantis III

*Atlantis III: The New World* (Cryo, 2001) plays from its start to its
end, new in 0.6.0: the intro, the start page and its five players, the
Hoggar, the Land of the Dead and the other worlds, every dialog with its
voices, 3D heads and subtitles, the inventory, the maps, every puzzle,
the ending and the credits, on Windows, macOS and Linux and in the
browser (see [The web version](#the-web-version)). It runs the
original's own menus and options; Atlantis Native's options menu (F10)
and HD mode are not part of it.

**Edition.** GOG.com's release is known (*Atlantis 3 - The New World*,
its `Game.exe` 3,473,408 bytes, MD5 `eb06eaa718877dfcabee6e8f89d85b31`)
in its four languages: English, French, German and Spanish. GOG.com
ships the same `Game.exe` in all four; the language is the installation's
(the one GOG.com's installer records, else the only folder of
`Datas\loc\text`), and the game library shows it: *Atlantis III,
GOG.com, English*. What the language changes is the original's too:

- the texts, voices and dubbed films of that language;
- the fonts' character set: the German installation's `font.txt` asks
  for Arial's Central European set, so a few bytes are other letters (in
  the credits, one `è` is shown `č`, as the original shows it); the
  English one asks for a Japanese set, which on a Windows with Japanese
  fonts gives the original a Japanese-style face: Atlantis Native draws
  English in Arial, as a Windows without them;
- the scarab case (Land of the Dead): only the English and German
  installations have its pictures under the name the game asks for
  (`Scarabee.spr`); the French and Spanish ones name the file
  `Scarabée.SPR`, so the original shows the panorama and the pointer
  only, and so does Atlantis Native. The case works the same either way;
- two French lines have no voice in the other languages: their subtitle
  stays until a click, as in the original;
- one line of the Rhea chapter's script (English and German).

Other editions (the retail CDs and DVDs) are unknown to the project and
untested: their `Game.exe` is refused with its size and MD5, which an
issue on GitHub can report so that it is added.

**The Italian Atlantis Collection.** The Italian DVD compilation of
2014 (*Atlantis Collection*) holds *Atlantis 3 - Il Nuovo Mondo* as an
installer: install it from the DVD, then point Atlantis Native at the
folder it created, the one holding `Game.exe` and `Datas` (by default
`Adventure Productions\Atlantis 3 - Il Nuovo Mondo` in the program
files; the DVD itself is not read). The game library shows it as
*Atlantis III, Atlantis Collection, Italian*. Its texts, voices and
films are Italian, and the intro ends with its Italian part
(`intro_ita.hnm`); the rest of its data is GOG.com's. Its `Game.exe`
(3,473,408 bytes, MD5 `0068f6ed52bcfed7908d7e65fb3de3b1`) is the one
GOG.com shipped before 2022 (an older GOG.com installation with it is
shown as *Atlantis III, GOG.com (2015 / 2018 build)*), the same program
but for three changes of the 2022 file:

- the settings: this program reads `Datas\Atlantis4.cfg`, a file no
  installation has, while its options page writes `Atlantis3.cfg`; so
  the original starts with its defaults every time (16-bit colours,
  800 x 600) and forgets the options chosen. Atlantis Native reads
  `Atlantis3.cfg` as the 2022 program does (`fix_cfg_name`, on;
  `--original` or `fix_cfg_name = off` in `settings.ini` starts on the
  defaults, as the original);
- the save thumbnails: this program stores every pixel of their rows
  (the 2022 one leaves out a column), and Atlantis Native writes them as
  this program does (the French CD's program does the same);
- which Windows message tells the game that its window lost or got the
  focus: nothing changes in Atlantis Native, whose window does not use
  them.

As in GOG.com's French and Spanish installations, the scarab case's
pictures are named `Scarabée.SPR`, which this program does not find: the
case is not drawn, as in the original.

**The French CD.** Cryo's French retail edition (2001, three CDs) is
known too: its `Atlantis3.exe` (3,379,200 bytes, MD5
`f81dd8d2e49003b2ba53b48b4a21c2ec`) is installed by the CD's installer
with part of `Datas` (the intro, the menus, the scripts, the texts and
the sounds); the panoramas, the place animations and most videos and
voices stay on the discs. Point Atlantis Native at the installed folder
with the images of the three CDs (`.iso`, or copies of the CDs) in it or
in a folder inside it (from the terminal, `--discs <folder>` names
another folder; the web page takes copies of the CDs, see [The web
version](#the-web-version)); the game library shows it as *Atlantis III, CD,
French*. Its data are GOG.com's French files, file for file. Its program
is two years older than GOG.com's, and Atlantis Native plays it as it
plays:

- the discs: the game asks for disc 2 when a new game starts, disc 3
  for Baghdad and Rhea, any disc for the inter-dimension; Atlantis Native
  takes the disc asked for at once (no disc request page), and a file
  of another disc (the Palaeolithic is on disc 1 only) is read from that
  disc; five place animations of the Hoggar differ on disc 2 and are
  read from it, as the original does; the saves record the disc
  (`CurrentCD`);
- the scarab case: the CD's program opens `Scarabée.spr`, which the
  French data has, so the case and its scarab are drawn (GOG.com's
  program looks for `Scarabee.spr` and draws nothing in French);
- the subjects menu: a click on the ninth subject of a character (third
  column) does nothing, as in the CD's program;
- the Isis puzzle of the land of the dead keeps the pointer it had when
  its views are entered (GOG.com's program resets it).

The web version does not read the CD's discs yet.

**The North American CD.** DreamCatcher's *Beyond Atlantis II: New
Worlds Await You…* (2001, three CDs) is the same game in English: install
it from the first CD, then point Atlantis Native at the folder the
installer created (the one holding `Beyond Atlantis 2.exe` and `Datas`)
with the images of the three CDs (the `.bin` files of a Redump dump, an
`.iso`, or copies of the CDs) in it or in a folder inside it, as for the
French CD. The game library shows it as *Atlantis III, CD, English
(DreamCatcher, 2001)*. Its data are GOG.com's English files but for its own
intro (`intro_usa.hnm`), a few texts naming the game *Beyond Atlantis
II*, dialog subtitles with a few coarse words left out, and fonts asking
for the Central European character set (an `è` of the credits is drawn
`č`, as in the German edition). Its program (`Beyond Atlantis 2.exe`,
3,366,912 bytes, MD5 `df6faa0cde4478943307e90aed65979d`) is the French
CD's a month later with some of GOG.com's later changes, and Atlantis
Native plays it so:

- the discs are asked for as on the French CD (disc 2 for a new game,
  disc 3 for Baghdad and Rhea), and the saves record the disc;
- the scarab case, the subjects menu, the Isis puzzle's pointer and the
  intro are GOG.com's program's: the case is drawn (the data has the
  pictures under both names), a ninth subject is clickable, the pointer
  is reset in the Isis views, the intro is `intro_usa.hnm` alone.

**The Portuguese CD.** *Atlantis III: O Novo Mundo* (Playgames, 2002,
three CDs) installs and opens as the French CD does (the folder with
`Atlantis3.exe` and `Datas`, the three CD images in it or in a folder
inside it; a CloneCD dump's `.img` files are read as they are). The game
library shows it as *Atlantis III, Portuguese CD, Portuguese (Playgames, 2002)*. Its
voices, texts and films are Portuguese, the rest GOG.com's data (its
English scripts and films where GOG.com's French and English differ). Its
program (3,424,256 bytes, MD5 `e5e89f926f80be9ce06a324f27018e89`) is the
North American CD's rebuilt two weeks later, and Atlantis Native plays it
as that one: the discs asked for as on the French CD, the scarab case,
the subjects menu, the Isis puzzle's pointer and the intro (`intro.hnm`)
as GOG.com's program.

**The Swedish CD.** *Atlantis 3: Den nya världen* (Toptronics, 2002,
three CDs) is the Portuguese CD's edition in Swedish: the same program
and data but for the Swedish voices, texts and films. It installs and
opens the same way (ISO images); the game library shows it as *Atlantis
III, Swedish CD, Swedish (Toptronics, 2002)*, telling it from the
Portuguese CD by the language of its installed data.

**The Taiwanese CD.** 亞特蘭提斯Ⅲ 失落的帝國 (Interwise, 2002, three CDs)
is the same program with Traditional Chinese texts and menus and English
voices. It installs and opens as the Portuguese CD does (ISO images); the
game library shows it as *Atlantis III, Taiwanese CD, Traditional
Chinese (Interwise, 2002)*. The texts are drawn in the player's
`mingliu.ttc` (its face PMingLiU, the one a Traditional Chinese Windows
gives the game) when it is copied into the installed folder, else in the
bundled Noto Serif TC; they are measured and broken per character, with
the original's rules for Chinese punctuation (a comma or a closing mark
never starts a line, an opening mark never ends one).

**The Chinese CD.** 亚特兰蒂斯3 新世界 (2002, three CDs) runs the
English game with Simplified Chinese subtitles, captions, object names
and tooltips (the credits stay English) and English voices. Its first
disc holds the game ready to play in its `GAMEDATA` folder: copy that
folder (it holds `Atlantis3.exe`, `GSooAPI.res` and `Datas`) and pick
it, with the images of the three CDs (the `.bin` / `.cue` of a dump are
read as they are) in it or in a folder inside it. The game library shows
it as *Atlantis III, Chinese CD, Simplified Chinese (2002)*; without
`GSooAPI.res` it is the English game. The Chinese comes from the text
hook the disc runs beside the game, and the port draws it as the hook
does: in a small 14-pixel SimSun, three pixels right of and below where
the English line would start (so a centred caption's Chinese starts
where its first English letter would), a text wider than the screen cut
into lines that climb up from there. It is drawn in the player's
`simsun.ttc` when it is copied into the folder, else in the bundled Noto
Serif SC.

**The Czech CD.** *Atlantis 3* as the magazine GAME4U's *Speciál 10*
(2003, three CDs) installs and opens as the French CD does (the `.bin`
images of a dump are read as they are). The game library shows it as
*Atlantis III, Czech CD, Czech (GAME4U Speciál 10, 2003)*. Its voices and texts are
Czech (drawn in the Central European character set) and its intro ends
with a Czech part (`intro_cze.hnm`); the rest is the North American CD's
data. Its program (3,379,200 bytes like the French CD's, but another
file: MD5 `344f2149ce56096f1988b1621a00bc10`) is the North American CD's
game code a week earlier, and Atlantis Native plays it as that one.

**How it was checked.** The port follows the original program's code,
address by address, and automated tests replay what that code computed
under emulation: the whole story played with the mouse from a new game
to the credits (every script variable after every step), every puzzle's
board, the menus at the three screen sizes, the dialogs' text layout and
lip-sync, the videos and the panoramas in 16 and 32 bits. Beyond those
replays it has been tested by the developer's own play, not yet by many
players: please report what looks wrong.

**Finding it.** The [game library](#several-editions-the-game-library)
finds GOG.com's installation (its entry in the Windows registry, and the
usual folders, as for Atlantis II) and the Italian *Atlantis Collection*'s
(in `Adventure Productions` in the program files), and **Add a game
folder...** takes
the installation folder, the one holding `Game.exe` and `Datas` (for
example `C:\Program Files\GOG Galaxy\Games\Atlantis 3`). From the
command line, give that folder:

    atlantis-native "C:\Program Files\GOG Galaxy\Games\Atlantis 3"

The game opens in its own window: in full screen when the original's
settings say so (its `FullScreen`, which Alt+Enter changes), or with
`--fullscreen`. `--no-intro` starts on the start page. Started from the
library, Shift held in its first two seconds goes back to the library's
screen (there is no F10 menu to do it later: quit, then start Atlantis
Native with Shift held or with `--launcher`).

### Atlantis III controls

| Input | In the game |
|---|---|
| Mouse | turns the view; in the menus, the inventory and the puzzle screens, moves the game's pointer |
| Left click | goes, takes, uses, talks; the next dialog line; in the menus, chooses |
| Right click | opens or closes the inventory; closes the subject menu |
| Escape | the game's menu in the view (save, load, volumes, options, quit; its Back button returns to the game); skips a cinematic, ends a travel video, leaves the puzzle screens that the original lets it leave (the tower's map, the unicorn, the game boy, the jewel case, the skull); on the credits, quits. Like every key (Alt+Enter too), not while a puzzle's animation holds the controls (a throw of the spinning top or of a stone, a corridor door, the fisherman's scale, the demon's turn in the tower), as in the original |
| Space | skips a cinematic |
| Alt+Enter or F11 | full screen on and off (kept in `Atlantis3.cfg`, as the original keeps it) |
| F12 | a screenshot of the game's picture (desktop only) |

The window keeps the mouse while it has the focus, as the original reads
the mouse directly and draws its own pointer; switch to another window
(Alt+Tab) to let it go.

### Options, saves and settings

The game's options page is the original's: the crosshair, 16 or 32 bits,
smoothing, subtitles, the screen size (640 x 480, 800 x 600 or 1024 x
768), the texture size and the mouse's vertical direction. A size or
depth change applies when the menu is left, as in the original: the
window takes the new size (in full screen the picture is scaled to the
screen).

The texture size 1024 makes the game look for its 1024-pixel panoramas
and place animations and its 800-pixel videos, as the original does;
GOG.com's release has none of them, and on GOG.com the original's
options page leaves the texture button off and sets 512 itself.

**Bug fix.** GOG.com's Spanish installation ships an `Atlantis3.cfg`
that asks for 1024: in the original, until the player first opens the
options page, the panoramas show plain colours and the place
animations, cinematics (but the intro), dialog films and travel videos
are missing. Atlantis Native applies the options page's own rule at
start-up instead, so the Spanish edition plays as the others
(`fix_warpres_cd`, on; it also uses 512 whenever the installation has
no `Datas\warp\Warp1024` folder). `--original` turns it off, for that
run only, and so does `fix_warpres_cd = off` in `settings.ini` (in the
same `atlantis3` folder as the saves); the game then does what the
original does, the reset at the options page included.

**Bug fix.** The original starts in 16-bit colours: no shipped
`Atlantis3.cfg` names a colour depth, and 16 bits is its default, so the
first start shows banded colours until the player picks 32 bits on the
options page. Atlantis Native starts in 32 bits when the file names no
depth (`fix_32bits`, on); a 16-bit choice on the options page is kept
(written as `PixelFormat = 16bits`, which the original reads too).
`--original` or `fix_32bits = off` in `settings.ini` starts in 16 bits,
as the original.

The saves (`save/game<player>_<number>.sav` with their thumbnails, as the
original names them), `Atlantis3.cfg` (the options) and `settings.ini`
(Atlantis Native's bug fixes) are kept in the `atlantis3` folder of the per-user data folder (see
[Players, checkpoints and settings](#players-checkpoints-and-settings)),
never in the game's folder: until the options page writes the player's
own, the installation's `Datas\Atlantis3.cfg` is read. The screenshots
(F12) go to `atlantis3/screenshots/` there. As in the original there are
no named saves: the menu's Save writes the next number for the current
player, and Load lists the newest first.

### Known differences

- The texts (subtitles, captions, the menus' tooltips) are drawn from the
  game's own font file (`font\Atlantis.ttf`, Arial) at the widths Windows
  gives it, so their places and line breaks are the original's; but the
  glyphs' antialiased pixels are Atlantis Native's own, not Windows'
  (GDI's grey levels are not reproduced), in 16 bits and in 32 bits
  alike.
- At the end of a script's wait the port shows the frame after the
  call that ends the wait, where the original shows it before; no
  difference on screen has been seen from it.
- After a 16 / 32-bit switch in the options, a place's extra pictures
  that a puzzle loaded before the switch are drawn only once they are
  loaded again (the original reloads a longer list of them).
- The heads' and the unicorn board's 32-bit drawing follows the
  original's code read statically; it was not run under emulation as the
  16-bit one was.
- The window, full screen and the display change are the port's (the
  original sets a DirectDraw display mode), as is the window keeping the
  mouse.
- In the browser: the sound starts with the first click or key; with
  the mouse taken, Escape first lets it go outside full screen (press it
  again for the menu; in full screen Chrome and Edge give it to the
  game); Alt+Enter and F11 use the page's full screen; there is no F12
  screenshot; the menu's Quit returns to the page.

## Atlantis Evolution

*Atlantis Evolution* (2004) plays from its start to its end: the two
splash screens, the main menu (new game, continue, the chapters to
load, the options and the credits), then the whole story with its
dialogs and voices, the inventory, the documents, the saves, the deaths
and the ending, its videos and
sounds decoded as the original decodes them, on Windows, macOS and Linux
and in the browser (see [The web version](#the-web-version)). The
GOG.com edition is a program of Tetraedge Engine, not of Cryo's engine:
Atlantis Native plays it with an engine of its own, drawn by the
graphics card (OpenGL 3.3, or OpenGL ES 3.0; WebGL 2 in the browser) or,
without one, by the processor. It runs the original's own menus and
options; Atlantis Native's options menu (F10) and HD mode are not part
of it. The PortMaster build plays the first game only.

**Edition.** GOG.com's release is the one this section describes
(*Atlantis Evolution*, its `Atlantis Evolution.exe` 2,363,910 bytes, MD5
`f2de382af52f1d89e32ed7c286be8b4f`). The original 2004 CD program is
known too, in progress (see [The 2004 CD](#the-2004-cd-in-progress)).
Another program is refused with its size and MD5, which an issue on
GitHub can report so that it is added.

**Languages.** GOG.com's installation holds the five languages, English,
French, German, Italian and Spanish, and one program for all of them;
the language played is the one GOG.com's client installed (written in
the folder's `lang.ini`), as in the original, which has no language
menu. To play another, set `language` in Atlantis Evolution's
`settings.ini` (below) to `de`, `en`, `es`, `fr` or `it` (`auto` gives
`lang.ini`'s again), or start with `--atlantis4-view <folder> --lang fr`;
in the browser add `?lang=fr` to the page's address.

**How it was checked.** The port follows the original program's code,
and automated tests check it against what that code gives: the scripts
against the reference Lua, the layout formulas under emulation, every
picture, sound and video decoded to the same pixels and samples as the
original's decoders, and the whole story replayed from a new game to
the end. Beyond those it has been tested by the developer's own play,
not yet by many players: please report what looks wrong.

**Finding it.** The [game library](#several-editions-the-game-library)
finds GOG.com's installation (its entry in the Windows registry, and the
usual folders), and **Add a game folder...** takes the installation
folder, the one holding `Atlantis Evolution.exe` and `3D` (for example
`C:\Program Files\GOG Galaxy\Games\Atlantis Evolution`). From the
command line, give that folder:

    atlantis-native "C:\Program Files\GOG Galaxy\Games\Atlantis Evolution"

The game opens in its own window. As the original, it starts in full
screen (at the screen's own size); `fullscreen = off` in `settings.ini`
starts it in a window, of 1365 x 768 pixels (smaller when the screen
is), that can be resized. The interface is laid out on the window's
size, whatever it is, as the original lays it out on its window: the
pictures keep their proportions, without black bars added. Started from
the library, Shift held in its first two seconds goes back to the
library's screen.

### Atlantis Evolution controls

| Input | In the game |
|---|---|
| Drag with the left button | turns the view |
| Left click | goes, takes, uses (with the object selected in the inventory), talks; a topic of a conversation; the next line of a dialog; turns a document's page |
| The bag (bottom right) | opens the inventory: a click selects an object, a second click (or the quit button) closes it; an object can be dragged to an empty slot; its menu button saves and goes back to the main menu |
| Escape or Space | during a film, skips it (a bug fix, below) |
| F11 or Alt+Enter | full screen on and off (kept in `settings.ini`; the port's own keys) |

The original has no Escape key: the way out of the game is the
inventory's menu button (which saves, as the original's), then *Quit*
in the main menu, or closing the window. Videos show a skip button at
their top right after a click; a click on it skips the film.

**Bug fix.** The original reads no key at all, so a film can be skipped
only by clicking once to show its skip button, then clicking that
button. Atlantis Native also skips a film with Escape or Space
(`fix_skip_films`, on): the key does exactly what the button does, and
the game goes on as after the film's last frame (its end runs the same
way: the music back, then the scripts' own follow-up, the next place or
the tutorial). The click and the button work as in the original either
way. `--original` turns the fix off for that run, and so does
`fix_skip_films = 0` in `settings.ini` (below); in the browser the fix
is kept in the page's storage, on.

### Settings and saves

The game's own options are the original's: the four volumes (effects,
music, dialogs, videos), the inverted look, the compass and the
permanent help. They are kept, as the original keeps them, in
`options.xml` beside the saves. The saves are the original's files:
`save.xml` (continue), `0.xml` to `10.xml` (the chapters of the load
screen) and the autosave of each place. All of them are in
`atlantis4/Documents/Atlantis Evolution/` in the per-user data folder
(see [Players, checkpoints and settings](#players-checkpoints-and-settings)),
the original's `<My Documents>\Atlantis Evolution\`; the game's folder
is never written.

Atlantis Native's own settings for the game are in `atlantis4/settings.ini`
there, written with the defaults at the first start:

| Key | Values |
|---|---|
| `language` | `auto` (the installation's `lang.ini`, as the original), or `de`, `en`, `es`, `fr`, `it` |
| `renderer` | `gpu` (the graphics card) or `cpu` (the processor: slower, used when no OpenGL 3.3 or ES 3.0 context can be made) |
| `fullscreen` | `on` (the original's start) or `off`; F11 and Alt+Enter change it |
| `fix_skip_films` | `1` (Escape or Space skips a film, the bug fix above) or `0` (the original: the skip button only); `--original` gives `0` for one run |

### The 2004 CD (in progress)

The original program of 2004, sold on four CDs by The Adventure Company
(English; `Atlantis Evolution.exe` of 3,022,848 bytes, MD5
`2199bc93d2ac3f8b4279e0db898559e8`, dated 2004-09-28), is Cryo's engine
grown from *Atlantis III*'s, not GOG.com's 2012 program: Atlantis Native
plays it with its *Atlantis III* engine. The game library shows it as
*Atlantis Evolution (2004), CD, English*, beside GOG.com's edition.
The European English CD (Redump 111784 to 111787) holds the same four
discs' files, byte for byte: it installs the same program and plays the
same.

**Status.** Its logos, start page and menus, the saves, the panoramas
and chapter scripts, the dialogs and voices, the inventory, the music,
the Bink films, the ship's pitching and its eight mini-games run, each
traced to the original's code and checked piece by piece by automated
tests. It has not yet been played through from start to end: it is
playable, but in progress, and reports are welcome.

**What to point it at.** The CDs hold only the installer's compressed
archives (`Data1.cab` to `Data4.cab`), which Atlantis Native does not
unpack: install the game from its CDs (on Windows, or with Wine), then
add the folder the installer filled to the library, the one holding
`Atlantis Evolution.exe` and `cd0` to `cd4` (by default
`C:\Program Files\The Adventure Company\Atlantis Evolution`; **Find
installations** looks there). That folder holds all four discs: the
program switches from one disc's folder to the next itself, and the
CDs are not needed to play. Chosen in the folder picker, a CD (or a
folder of its images) is explained, not taken for a game. From the
command line, give the installed folder:

    atlantis-native "C:\Program Files\The Adventure Company\Atlantis Evolution"

(`--headless <folder> [frames] [--no-intro] [--screenshot <file.png>]`
plays its logos, skipped with `--no-intro`, and its start page without
a window.)

**Controls.** Those of [Atlantis III](#atlantis-iii-controls): the mouse
turns the view, a left click acts, the right button opens and closes the
inventory, Escape opens the menu, Space skips a film, Alt+Enter or F11
switches the full screen; every key also reaches the program's own
handlers, as the mini-games need. Started from the library, Shift held
in its first two seconds goes back to the library's screen.

**Saves and settings.** The saves (`save\`) and `Atlantis4.cfg` (the
options) are in `atlantis-evolution-2004/` in the per-user data folder;
until its menus write the player's own, the installation's
`datas\Atlantis4.cfg` is read. The game's folder is never written.

#### The Italian Atlantis Collection (2004 program)

The Italian DVD compilation of 2014 (*Atlantis Collection*) holds
*Atlantis Evolution* in its `Atlantis 4` folder as an installer
(`setup.exe` and `setup-1.bin` to `setup-4.bin`): the 2004 program, not
GOG.com's, rebuilt on 2004-10-07 (`Atlantis Evolution.exe` of 3,022,848
bytes, MD5 `13c57a6750a2e56ef187116a9c031ac5`), with Italian texts,
voices and films. The game library shows it as *Atlantis Evolution
(2004), Atlantis Collection, Italian*; it plays as the CD does (above).

**The second CD is missing.** The collection's installer does not
install the places, films and music of the game's second CD: its
`cd2\datas\` holds only the Italian films (`loc\bink\ita`), and the
story moves to that disc at chapter 10. Atlantis Native says so when
the folder is chosen, and does not start it. The English 2004 CD
(The Adventure Company, or the European English CD) holds those files:
install it (on Windows, or with Wine), then copy the `cd2` folder of
its installation into the collection's installation folder, merging it
with the `cd2` folder already there (the Italian `cd2\datas\loc\bink\ita`
stays; the English `loc\bink\gbr` it brings is not used). The English
CD's other three discs hold the same language-free files as the
collection's but for seven (the language menu's pictures, one chapter
script and one subtitle timing file), so its second disc is the closest
copy known of the one the collection lacks. Its eleven films with
Italian voices then take their subtitle timings from the English disc
(the collection retimed one such file on the third disc, so the Italian
second disc may have differed there). Then add the folder to the
library again.

#### The Czech Level DVD (2004 program)

*Atlantis Evolution CZ* came as a full game on the DVD of the Czech
magazine *Level* 153 (CINEMAX, 2007), in its `Atlantis Evolution`
folder as an installer (`setup.exe` and `setup-1.bin` to `setup-7.bin`):
the 2004 program (the same file as the Italian collection's), with
Czech texts and the English voices and films. Install it (on Windows,
or with Wine), then add the folder its installer created (by default
`C:\Program Files\Atlantis4`) to the library: it shows as *Atlantis
Evolution (2004), Level DVD (CINEMAX), Czech* and plays as the CD does
(above). All four CDs' files are installed; the DVD is not needed to
play.

## The Secrets of Atlantis

*The Secrets of Atlantis: The Sacred Legacy* (*Atlantis V*, Nobilis,
2006; in French *The Secrets of Atlantis : L'Héritage sacré*) is the third
program of Cryo's *Atlantis III* engine, after *Atlantis III* and the
2004 *Atlantis Evolution*; its story is written in Lua 5.0. Atlantis
Native plays its French DVD with its *Atlantis III* engine and runs the
DVD's own scripts (the compiled Lua 5.0 chunks of your copy, loaded as
they are), and its international DVD (English, German, Italian,
Spanish), whose scripts are the same story as Lua 5.0 source, compiled
as Lua 5.0 compiles it, and its North-American CDs (*The Secrets of
Atlantis*, The Adventure Company, 2007, three CDs, English), whose data
are the international DVD's English ones in an InstallShield set spread
over the three discs, plus The Adventure Company's logo film, and
*The Secrets of Atlantis* from the Italian *Atlantis Collection* DVD
(Anuman Interactive, 2014), whose installer puts the international
DVD's files (the language chosen, of the four) beside its own
unprotected program. The game library shows the French DVD as *The
Secrets of Atlantis : L'Héritage sacré (2006), DVD, French*, and the
international DVD once per language, *The Secrets of Atlantis: The
Sacred Legacy (2006), DVD, English* (German, Italian, Spanish): the
original's installer asks for one language and installs it, and the
game has no language option of its own, so here each language is an
entry to play. The CDs are *The Secrets of Atlantis (2007), 3 CDs,
English*, and the Italian *Atlantis Collection*'s install *The Secrets
of Atlantis (2014), Atlantis Collection, installed, Italian*
(or the language installed). The international DVD started from the command line
without a choice plays the system's language when it is one of the
four, else English; its cabinet's path chooses one
(`atlantis-native "D:\datas_german.cab"`).

**Status.** It plays from its logos and main menu through the nine
chapters (the zeppelin, the Empire State Building's floors, Macao,
Ishtar's palace, Mesopotamia) to the last film and the credits, with its
dialogs and subtitles, the subject menu, the inventory and its compound
objects, the examine view, the saves and the autosave, the deaths
(the game over page, then the last autosave), the music and the twenty
puzzles (poker included). The whole story is checked by an automated
walkthrough that plays the DVD's own scripts chapter by chapter, by
clicks as a player makes them; it has not yet been played through by
many players: reports are welcome. What is missing is listed below.

**What to point it at.** You need your own DVD, in any form: the DVD's
drive, or a copy of its files (the folder holding `DATAS.cab` and
`DATAS_french.cab`, or `datas.cab` and `datas_english.cab`,
`datas_german.cab`, `datas_italian.cab`, `datas_spanish.cab`), the DVD's image (an `.iso`) or the folder holding
it, or the folder where the DVD's installer put the game (the one with
`Datas`). For the North-American CDs: a folder holding a copy of each
disc in a folder of its own, side by side (`data1.hdr`, `data1.cab`,
`data2.cab` and `bin\` from the first disc, `data3.cab` from the second,
`data4.cab` from the third), the three discs' files copied together
into one folder, the folder holding the three CD images, or the folder
where the CDs' installer put the game. For the Italian *Atlantis
Collection* DVD: the folder its installer (`Atlantis 5\Setup.exe`)
created, by default `Anuman interactive\The Secrets of Atlantis` in the
program files (the one with `The Secrets of Atlantis.exe` and `datas`);
Atlantis Native does not read the installer's `setup-1.bin` to
`setup-3.bin` itself, so install the game first (on Windows, or with
Wine; `innoextract --language=it` gives the same files in its `app`
folder), and it then plays in the language installed. The CDs' files are spread over
the three discs, so one disc alone does not play (in a drive, copy the
three, see below). The cabinets are read in place: nothing is unpacked, nothing
is installed. Played from the DVD or its image, the game library offers
to copy it to the computer once (see below). The DVD's program (`The secrets of Atlantis.exe`), the CDs' (`bin\The Secrets of Atlantis.exe`) and the Collection's (`The Secrets of Atlantis.exe`) are never
run nor read beyond their identification. From the command line:

    atlantis-native D:\
    atlantis-native "C:\Games\soa-fr.iso"
    atlantis-native --atlantis5 <disc, image or folder> [--fullscreen] [--headless] [--screenshot <file.png>]
    atlantis-native --atlantis5-install <disc or image>

**Controls.** The mouse turns the view; a left click acts on what is
under the screen's centre (the cursor shows a move, an action or a
look); the right button opens the inventory with an empty hand, or puts
the hand's object back; on a character, a left click with an empty hand
opens its subjects; Escape or Space skips a film, Space a dialog, a left
click a dialog's line; Escape in play opens the menu (save, load,
options, quit); F11 switches between the window and the full screen
(`--fullscreen` starts in it).

**Saves.** The saves (`autoslot`, which the chapters and puzzles write,
and the slots of the save page) are in `atlantis5/saves/` in the
per-user data folder. The DVD's files are never written.

**Starting from the DVD.** The cabinets are compressed as long streams:
the first start from the DVD reads about 460 MB before the logos (some
seconds on a fast drive, longer on a slow one) and more on the way to
the first view. Native keeps index files of what it decoded
(`atlantis5/cabinets/` in the per-user data folder, about 26 MB), so the
next starts read only a few MB. Deleting that folder is safe: the next
start is slow again. From the DVD's image (or a copy of the DVD) on a
hard disk the first start takes some seconds (about 5 s to the first
view in a test run on a recent computer), the next ones under a second;
an installed game has nothing to decode.

**Copying the DVD to the computer.** To play without the disc and
without its slow first start, copy it once: **Copy to this computer** in
the [game library](#several-editions-the-game-library) (under the game's
name when it is read from the DVD or its image), or from a terminal
`atlantis-native --atlantis5-install <disc or image>`, which prints the
progress and then puts the copy in the game library in place of the
disc. The DVD's cabinets and program (about 1.4 GB, 1.7 GB for the
international DVD, the free room checked first) go to `atlantis5/disc/` in the per-user data folder; the
copy is read as the DVD is (nothing unpacked), and the index files
above serve both. A copy cancelled or cut short goes on from the files
already copied whole the next time.

**Copying the CDs.** With one drive, the CDs are copied one after the
other into `atlantis5/cds/` in the per-user data folder (about 1.5 GB):
add the first CD's drive to the game library (or choose it as the game
folder) and choose **Copy to this computer**; once a disc is copied the
library asks for the next one, and the disc in the drive is read with
those already copied. After the third, the copy plays without the
discs. If a disc cannot be read (a scratch), the copy stops with the
error: clean the disc and choose Copy again, which goes on from the
files already copied whole.

**In the browser.** The web version plays it too (see
[The web version](#the-web-version)): from the DVD's image, the DVD, a
copy of its files or an installed folder, picked at each visit, or a
folder holding copies of the three North-American CDs (one folder per
disc or their files together; the CDs' images are not read in the
browser). The
browser keeps no index of the cabinets: each start from the DVD or its
image reads about 450 MB of it before the logos. The saves are kept in
the browser's storage (about 190 KB each, some twenty fit), not in a
folder.

**What is missing.**

- Two fonts of the game (Lucida Sans Unicode and Lucida Console: the
  inventory's and the credits' texts) are the system's own on Windows;
  where they are not installed (usually macOS and Linux) Liberation Sans
  stands in, which has other metrics.
- The display options (the resolution and depth of the graphics page)
  change nothing: the picture is the game's 1024 × 576, scaled to the
  window.
- Six sprites of a Mesopotamian temple's engraved prong are missing from
  the French DVD itself; the scripts run without them, as the original
  does.
- The North-American CDs hold a third logo film, The Adventure Company's
  (`Logo_TAC.bik`); where their program plays it among the start's logos
  is not known yet, so Native plays the DVDs' two (Nobilis, then AIE).
  The CDs have been tried from copies of their files on a hard disk, not
  yet from their drive or their images.
- Only the French DVD has been tried. The international DVD has the
  same layout (`DATAS.cab` and one `DATAS_<language>.cab` per language),
  which is read, but it has not been tried. Android does not play it
  yet; the web version does (see [The web version](#the-web-version)),
  tried in Edge from the DVD's image to the main menu, a new game's
  first view and its autosave.

## Command line

`atlantis-native --help` (or `-h`) prints every option, one line each,
the development ones apart, and the rules of the data folder.

The game folder can be left out of each of these: the game library
decides (except with `--headless`).

`atlantis-native --launcher` opens on the game library's screen, even
with one game in it (holding Shift at start-up does the same). The Windows
release build has no console: redirect its output to a file
(`atlantis-native.exe --headless C:\game > out.txt`) to read it.

`atlantis-native --list-games` prints the games found on this computer,
of every game (what **Find installations** adds to the library), one per
line: the game and its edition, then its folder (with the Windows
release build, redirect it to a file:
`atlantis-native.exe --list-games > found.txt`).

`atlantis-native --support-screen` shows the
[support screen](#the-support-screen) at start-up, whatever its counts
say.

A language of Cryo's DVD is given as its folder below the disc's root,
`/path/to/side/FACE_B/ITA` (with the images of the sides, that path below
their folder, `/path/to/images/FACE_B/ITA`, though no such folder exists);
the DVD's root alone lists its languages' paths.

`atlantis-native --new-game /path/to/game` skips the start-up videos and
the player screen.

`atlantis-native --original /path/to/game` plays the original game, bug for
bug (see [Enhancements](TECHNICAL.md#enhancements)), and starts with the
original's options (SUBTITLES off, OMNI 3D MODE 1, the volumes 127, 110,
110 and 110) whatever `settings.ini` keeps; with Atlantis II too
(its music tracks then lose their last ~5.8 s when another follows, as
in the original), Atlantis III (GOG.com's Spanish edition then starts
with the texture size its `Atlantis3.cfg` asks for, 1024) and GOG.com's
Atlantis Evolution (Escape and Space then do not skip its films).

`atlantis-native --hd /path/to/game` starts in the [HD mode](TECHNICAL.md#hd-mode),
whatever `settings.ini` says.

`atlantis-native --widescreen /path/to/game` starts in the HD mode with
the widescreen option on, for this run (`settings.ini` is not changed).

With Atlantis II, `--hd` and `--widescreen` turn on its HD mode for the
run, `--size 1920x1080` sizes its window and `--resolution 800x600`
chooses the original's 800 x 600 screen (see [Atlantis II](#atlantis-ii)).

With Atlantis III, `--no-intro` starts on the start page, `--fullscreen`
opens in full screen, and `--headless /path/to/game [frames] [--screenshot
shot.png]` plays the intro and the start page without a window (frames
of 1/60 s) and writes the screen; the other games' options are refused
(see [Atlantis III](#atlantis-iii)).

With Atlantis Evolution, `--fullscreen` opens in full screen whatever
`settings.ini` says; the other games' options are refused (see
[Atlantis Evolution](#atlantis-evolution)). `--atlantis4-view <folder>`
starts its development viewer, with shortcuts past the menus: `--node
<node>` a new game at that node, `--save <file>` that save of the
backup folder; `--lang <de|en|es|fr|it>` the language, `--cpu` the
processor's renderer, `--gpu-check` a comparison of the graphics card's
frames with the processor's once a second (in the log).

`atlantis-native --fullscreen /path/to/game` opens the window in full
screen (F, F11 or Alt+Enter switches it back): for a launcher such as the
Ports of Batocera on a Raspberry Pi. The options menu's **Start in full
screen** does the same for every start (see [Full screen](#full-screen)).

`atlantis-native --data-dir <folder>` keeps the saves, settings, game
library and log of this run in `<folder>` (made if missing; also
`--data-dir=<folder>`). The environment variable `ATLANTIS_NATIVE_DATA`
does the same: trial runs that must not touch your own saves. See
[where they live](#where-the-files-live).

`atlantis-native --atlantis5-install <disc or image>` copies The Secrets
of Atlantis's DVD (its drive, a copy of its files, or its image) to
`atlantis5/disc/` in the data folder and puts the copy in the game
library in place of the disc (see
[The Secrets of Atlantis](#the-secrets-of-atlantis)).

`atlantis-native --headless /path/to/game [frames]` runs a new game without
a window, with no input and the sound mixed and dropped, and prints what it
did (the places, videos, sections, dialog lines and voices).

`atlantis-native --puzzle <n> [--object <id>] /path/to/game` (a testing
aid, with or without `--headless`) plays puzzle `n` (the scripts'
StartPuzzle number, 0..16) at once, with object `id` in hand (322, the
missing tile, for the sliding puzzles 6, 7 and 14), reports its result,
then starts a new game.

## Players, checkpoints and settings

There are no free saves: as in the original, the game saves itself at
every chapter change, in the original's own files: `players.atl` (the
player list) and `p<letter><chapter>.gam` (one checkpoint per chapter and
player, the original's 2639-byte format). The load picker of the in-game
menu lists the current player's checkpoints by their chapter names. The
files are kept in the data folder, in one folder per game build
(`<data folder>/<build>`).

### Where the files live

The data folder is the first of these that applies:

1. `--data-dir <folder>` on the command line;
2. the folder the environment variable `ATLANTIS_NATIVE_DATA` names;
3. the **portable mode**: when a file named `portable.txt` (its content
   does not matter) or a folder named `data` is next to the program, the
   `data` folder there (made if missing). On macOS "next to the program"
   is the folder holding `Atlantis Native.app` (a `portable.txt` inside
   `Atlantis Native.app/Contents/MacOS/` works too). Everything then
   stays in the program's folder: copy it to a USB stick, or delete it to
   remove the game and its saves. (The folder must be writable: not in
   `C:\Program Files` or `/Applications` unless you run as their owner.
   On Windows, check the file is not `portable.txt.txt`.) The desktop
   builds only: not the web version or the PortMaster port;
4. the per-user folder, as before:

| System | Folder |
|---|---|
| Linux and other Unix systems | `$XDG_DATA_HOME/atlantis-native` (by default `~/.local/share/atlantis-native`) |
| macOS | `~/Library/Application Support/atlantis-native` |
| Windows | `%APPDATA%\atlantis-native` |

Without `portable.txt` or `data` next to the program nothing changes:
the saves stay in the per-user folder. To move to the portable mode,
make the `data` folder next to the program and copy the per-user
folder's contents into it. The log names the folder used and why
(`data folder ... (Portable)`).

(`games.txt`, the game library, `support.ini`, the counts of the
[support screen](#the-support-screen), `atlantis-native.log` and
`game-files/`, the copies made from the discs, are in the data folder
itself.) Atlantis II's saves and settings are in its `atlantis2` folder
there, Atlantis III's in `atlantis3` (with its F12 screenshots in
`atlantis3/screenshots`; see [Atlantis III](#atlantis-iii)), Atlantis
Evolution's in `atlantis4` (see [Atlantis Evolution](#atlantis-evolution)),
the 2004 program's in `atlantis-evolution-2004` and The Secrets of
Atlantis's in `atlantis5` (its saves in `atlantis5/saves`, the
cabinets' index files in `atlantis5/cabinets`, the copy of its DVD in
`atlantis5/disc`; see [The Secrets of Atlantis](#the-secrets-of-atlantis)).

### Players and checkpoints

On its first start with a game whose folder holds an original
`players.atl` (an installation the original game played), the port copies
it and its checkpoints into that folder; the game folder is only read.
Files written by the port can be copied back for the original game.

Deleting a player deletes that player's own checkpoints; the players after
it move up with their files. (The original deletes the files of the letter
of the row, which after an earlier deletion can be another player's and
leaves the deleted player's files behind.)

The files are those the build you play writes: the 1997 CDs write a
95-byte `players.atl` (five chapter and letter bytes, where the later
builds write six), and the May 1997 English, French and German ones
store typed names in capitals.

The same folder holds `settings.ini`: the options of the game's menus
(subtitles, OMNI 3D mode, the master, music, effects and voices volumes,
127, 110, 110 and 110 at first as in the original, which also keeps
them in each checkpoint and sets them again when one is loaded) and the [enhancements](TECHNICAL.md#enhancements), one `name = on|off` line
each: one per bug fix (`fix_music_loop`, `fix_cinema_sound`, `fix_head_overlay`,
`fix_bar_slide_out`, `fix_pickup_icon`,
`fix_menu_records`, `fix_fifth_player`, `fix_snakes_first_win`,
`fix_puzzle_escape`, `fix_gameover_puzzle`, `fix_any_disc`,
`fix_load_order`, `fix_hexagon_pieces`, `fix_loadmusik`, `fix_sharp_s`,
`fix_disc_revision`, `fix_menu_line_width`, `fix_chinese_rows`,
`fix_subtitles_toggle`, `fix_dos_letters`, `fix_startup_logos`), `restored_content`, `ui_ux`, `arrow_keys`
(the arrow keys turn the view and the LOAD list takes Enter and ↑ ↓,
`on` by default) and `background_run` (the game goes on while its
window is not the active one, `on` by default; off, and with
`--original`, it stops as the original does, its clocks still counting
the time away; the desktop builds only). SUBTITLES is off at first, as every start of the
original; `--original` starts with it off whatever `settings.ini`
keeps (a `settings.ini` written by an earlier version keeps the `on`
it was written with), and also with OMNI 3D MODE 1 and the volumes
127, 110, 110 and 110, as every start of the original; a checkpoint
loaded then sets the ones it holds, and a choice confirmed in the
menus is saved as usual. Without `--original` the OMNI 3D mode and the
volumes start as `settings.ini` keeps them. A
`settings.ini` written by an earlier version, with its single
`minor_bug_fixes` line, is still read: that line sets every fix. It also keeps `music_on_disk`, the music tracks the original game
would have copied to its folder (it reads them from the archives here),
so that this set outlives the session as the original's copies do,
`graphics = original|hd`, the graphics mode of the options menu (F10;
`original` by default), and the HD mode's picture options (see
[HD mode](TECHNICAL.md#hd-mode)): `hd_panorama = bicubic|bilinear`,
`hd_sharpen = on|off`, `hd_interface = smooth|pixels` and
`hd_sharp_subtitles = on|off`, `hd_widescreen = on|off` and
`hd_video_sides = black|blur|zoom|panorama` (by default `bicubic`, `on`,
`smooth`, `on`, `off`, `black`), and `fullscreen = on|off`, the options
menu's **Start in full screen** (`off` by default; switching full screen
during a game sets it).

The web build keeps its players, checkpoints and settings in the
browser's storage (`localStorage`, one entry per file, kept per site and
per browser). It too takes over the `players.atl` and checkpoints of the
picked folder on its first start. Atlantis II's files there are under
`atlantis-native/atlantis2/`: the saves (`save/atl<player>_<slot>.sav`,
the original's files), `atlant2.cfg`, `settings.ini` and
`music_copies.txt`, shared by its editions as on the desktop (the saves
of the picked folder are not taken over, as on the desktop). A browser
gives a site about 5 MB of this storage, shared by the four games (and,
on GitHub Pages, by the other pages of the same site; Atlantis III's
thumbnails make its saves a few KB each): an Atlantis II save
takes one or two KB there (its file is compressed: the first one in
Tibet, 632 bytes, is 844 characters), so thousands fit. When the browser
refuses a file all the same, the page says so at its top: that save was
not kept, erase saves you no longer need.

## Known differences from the original

(For the first game; Atlantis III's are in [its section](#atlantis-iii).)

- The window: the game runs in a resizable window (the picture scaled,
  in its 4:3 proportions) rather than fullscreen at 640x480.
- The saves are in a per-user folder, not in the game folder (see above);
  deleting a player deletes its own checkpoints.
- The subtitles of the 2001 and GOG.com builds are drawn with Liberation
  Sans, which has the metrics of the original's Arial (see
  [Subtitles](TECHNICAL.md#subtitles)), as are the August 1997 French,
  German and US English CDs', the Spanish and Italian CDs' and the
  Czech CD's (its texts read in the Central European code page, as a
  Czech Windows draws them), the Brazilian CD's and the Polish CD's (the
  Central European code page too); the May 1997 English, French and
  German CDs' and the Dutch and Swedish CDs' are drawn with their own
  pixel font, as they did (the accents and umlauts included). The Chinese CDs' are drawn with the
  player's own MingLiU or SimSun when `mingliu.ttc` (Traditional) or
  `simsun.ttc` (Simplified), from a Windows `Fonts` folder, is put in the
  game folder (or beside the disc images), else with the bundled Noto
  Serif TC or SC. A MingLiU older than version 7.00 (the one of Windows
  XP and earlier) is not used, although it is the player's own: its
  characters draw right only through the font's hinting programs, which
  the port does not run, so Noto Serif TC is drawn instead.
- The engine runs at a steady 60 steps per second; the original's loops
  run as fast as the machine allows.
- The [enhancements](TECHNICAL.md#enhancements) on by default: the music loops
  seamlessly; a cinematic that follows another whose sound still plays
  has its own sound (the original plays it silent); the SPF overlays of some talking heads are drawn over the
  head; on the German CD, the `ß` that the
  LOAD list's fonts lack is drawn as "ss" (the original leaves a gap);
  on the Dutch CD, the credits text and the player-name fonts are disc
  1's whatever the disc (the original shows disc 2's older revision while
  disc 2 is in use), and on the May 1997 German CD the credits font
  (discs 2 to 4 draw its `b` 2 pixels to the right); on the Italian CD, the buttons and lines of the
  menus answer over the whole drawn word (the original's zones stop
  short of it: the right end of `OK` and `Annulla` does not answer); on
  the Simplified Chinese CD, every subtitle row starts and ends between
  two characters: the row after an ideographic space starts after the
  whole space (the original starts it in the middle of the space, and
  that row's characters come out wrong), and a punctuation mark is only
  taken where a character starts (the original also reads one across two
  characters and cuts in the middle of one): this mends the 72 shipped
  rows that come out wrong, in 50 lines; on the Chinese
  CDs, the options' SUBTITLES toggle answers over its own sprite while
  SUBTITLES is off (the original reads its record one byte out of step,
  so its click area takes a wrong width and height); each menu sets its
  click areas afresh at every visit (the original keeps one table of
  them for the whole session: on the May 1997 English and French
  CDs, after the sound options, the ARE YOU SURE ? prompt loses its left
  ornament, and on every CD the LOAD list's scrollbar knob, hidden while
  11 checkpoints or fewer were listed, stays hidden); with five players,
  OK on the fifth starts it with its name (the original empties that
  name, and the nameless player can no longer be chosen); Escape in a
  puzzle does nothing (the original then refuses the hexagon's right
  click and cuts the first line after the puzzle); after a timed game
  over or the in-game menu's LOAD or QUIT the game goes straight on
  (the original still opens a puzzle armed under the pointer and shows
  the game-over picture again); and the
  others of [the options menu](#the-options-menu). Each can be turned
  off alone in the options menu's "Choose the bug fixes...";
  `--original` turns them all off.
- On the Traditional Chinese CD, the one subtitle with no punctuation
  mark in its first 75 bytes (a game-over narration) is cut at 75 bytes;
  what the original does with it is not known.
- On the Chinese CDs, the opening video's captions are drawn over that
  video only. When it is cut short, the original goes on drawing them
  from memory it has freed over the videos of the next moments (until 94
  seconds after the opening began); what that shows is not known.
- Three paths of the 3D talking heads that no shipped head reaches are
  not ported (see [Layout](TECHNICAL.md#layout)).
- The May 1997 German CD's program answers four keys its developers left
  in, which the port ignores: `T` (each press, also typed in a player
  name) shows or hides a panel of 46 of the engine's variables over the
  left of the screen; `R` turns the ogre game's queen flag over, `F1` a
  look mode in which the view turns while the pointer is near the
  screen's edges, `F3` a flag nothing reads, each once per frame while
  the key is held.
- F10 (or O, for a keyboard without function keys; not while a game menu
  takes letters) opens the port's [options menu](#the-options-menu); the [HD mode](TECHNICAL.md#hd-mode) it offers is
  off by default.

## The icon

The program file (Windows Explorer, shortcuts) and the macOS app carry
the project's own icon: a full moon over the sea with Atlantis' spiral
tower (`assets/icon/`, drawn by `make_icon.py`). While the game runs, the
window (title bar, taskbar, Alt+Tab) and the macOS Dock show the icon of
your own `atlantis.exe`, read at start-up like the executable's tables
(the game's pictures are not ours to distribute). The support screen
shows it at 84x84 (`atlantis-native-84.rgb565`, made by
`make_support_icon.py`).
