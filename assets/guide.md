# Getting started

To use TeXora from a terminal, choose **? > Command-line tool**. To see what this computer has for TeXora, choose **? > System check**.

Open a PDF or a LaTeX file from the start page, or drop one on the window. Choose **New LaTeX presentation** to pick one of fifteen templates, each with its own colours and style: Classic Green, Midnight, Minimal White, Conference and Sunrise; four animated ones, Motion Lab, Flipbook, Media Studio and Video Guide, whose slides show animations, GIF frames and video clips playing; four accessible ones, Accessible Lecture, Accessible Media, Accessible Motion and Tagged Slides, that show how to make slides, videos and animations usable with a screen reader; and two documents that are not slides, Tagged Article and Media Handout, to test tagging and TeXora's packages in any LaTeX editor. **Video Guide** explains `\includevideo` slide by slide, with a video and a GIF that play inside the slides. Write your presentation in your own LaTeX editor: TeXora rebuilds the slides every time you save it. Recent files stay on the start page.

## Giving a talk

- Press **F5** to open the audience window. With a second display it goes fullscreen there. With one display, press **F11**.
- Move with the Right and Left arrow keys, Space or Page Up and Page Down. Add **Shift** to skip the overlay steps of a slide.
- **Down** and **Up** move a reading guide along the notes, one line at a time, so you can follow where you are. They never change the slide.
- **Teleprompter** (the button beside the presenter's, or View > Teleprompter): the whole talk's notes scroll smoothly by themselves in large text, with the current and next slide beside them. **K** plays and pauses, and the Speed control (or **[** and **]**) matches your reading pace. When the script reaches the next slide's notes, that slide comes on show (turn off **Follow slides** to move the slides yourself); changing slide brings that slide's notes to the reading line. **Dark** shows light text on a dark background, and **Background** and **Text** pick any colours.
- The buttons around the slide number go to the first, previous, next and last slide.
- To go to a slide, click the number in the toolbar, or press **G**, then type it and press Enter.
- Press **O** for the overview, and **Backspace** to return to where you were.
- The row at the top shows whether you are ready: how many displays there are, whether a duration is set and whether notes were found. Beside it is the time of day. **Present** opens the audience window, like **F5**; while it is open the row shows what the audience sees.
- Under the main panel are the timer, then the arrows that go back and on, with the slide number and overlay step between them.
- The line at the bottom shows your talk's sections in their colours, with a black mark where you are. Click a section to go to its first slide.

## Views

- **Presenter**: your notes with the current and next slide.
- **Large slide**: the slide fills the main area, with notes beside it and the drawing tools at its left.
- **Split (S)**: slide and notes side by side in one window. Drag the divider to resize them.
- **Overview (O)**: every slide at once.

Every panel fits its space by itself. Drag a divider between panels to resize them, in any view. Double-click a divider to fit it automatically again, or choose **Fit all panels automatically** in the View menu.

## Tabs

Each presentation has its own tab at the top, as in a browser. Switching keeps your place, notes, drawing and timer, and a running timer keeps counting. Home closes when you open a file; the TeXora icon at the top left brings it back. Press the **x** on a tab, or **Cmd/Ctrl+W**, to close it; your work is saved first. Closing your last presentation returns to Home, and closing Home with nothing else open closes TeXora. The audience window stays on its presentation while you use another tab.

## Bookmarks and questions

- Press the bookmark button, or **M**, to bookmark the current slide. Press it again to remove it.
- Press the question button, or **Q**, to mark a slide where someone asked something.
- Each mark can have a note, of one line or several. Just after you add a mark, a small card above the timer offers one: type it and press **Enter** or **✓** (**Shift+Enter** starts a new line), or **✕** to skip. A long note scrolls inside the box; drag the box's lower right corner to make it bigger. After a click on the button you can type at once; after **M** or **Q** the keys keep changing slides, so click the card to write in it. Left empty, the card goes by itself. In **Contents**, each note shows its first sentence with "…" under its mark: click it to read it all, click again to fold it, and double-click it (or use the note button beside the mark) to change it.

Marks show on the slide for you only, never for the audience, and bookmarks also show on the section line at the bottom. They are saved with the presentation. Open **Contents (T)** to see them all and jump to one. Each section has its own bookmark colour: click the coloured dot beside a section to change it.

## Audience screen

- **B** shows a black screen.
- **W** shows a white screen you can write on.
- **F** freezes the audience on one slide while you look ahead privately.

## Timer

The timer is under the main panel, left of the slide number. Click the duration beside the elapsed time (**Set duration** until there is one) to set the length of your talk; a label at the bottom then shows the time left, or how far ahead or behind you are. When you are behind, a button at the bottom right offers to skip the next slides that would make up the time. Use the play, pause and stop buttons, or click the elapsed time itself to pause and resume. Stop sets the clock back to zero and saves the run for Analytics. The time of day is in the top row, beside **Present**.

## Zoom

Turn the mouse wheel over a slide, or pinch on a trackpad, to zoom around the pointer. This works on the current slide, the next slide and a PDF notes page, in every view. For the current slide you can also use the toolbar buttons or the keys **+**, **-** and **0**. Drag to move around an enlarged slide, and double-click to fit it again. Over text notes, the same gestures change the text size.

## Drawing and pointing

- **D** pen, **H** marker, **X** eraser.
- **L** laser pointer, with colours in the toolbar.
- **Z** then drag to zoom into an area.
- **V** returns to the normal pointer.

## Speaker notes

Notes come from the notes pages in your PDF, from `\note{}` in your LaTeX, or from a notes file in the same folder as the presentation, named after it: for `Lecture.pdf` it is `Lecture.note.md` (Settings > Speaker notes shows the exact file). Notes saved as `Lecture.notes.md` by earlier versions are read too. In that file, each `## Slide N` heading starts a slide's notes.

To edit the current slide's notes, press the notes button beside the pointer, press **E**, or double-click the notes (on a zoomed notes page, the first double-click fits it again). Type, then press the tick or **Cmd/Ctrl+Enter** to save, or the cross or **Esc** to cancel. Clicking outside the notes box also finishes: if you changed something, TeXora asks **Save**, **Don't save** or **Keep editing**. On a slide without notes, **Write notes** does the same. For a PDF, your notes are saved in that file (for `Lecture.pdf`, `Lecture.note.md` beside it). For a `.tex` presentation they are saved in the source itself, as `\note{...}` in the slide, so the presenter and the LaTeX studio always show the same notes. A note shows at once when you save it; the slides rebuild in the background. To keep the .tex file unchanged, untick **Also save in the .tex file** under the editor (or in **Settings > Speaker notes**): notes then go into the `.note.md` file, as for a PDF. Either way they open with the presentation next time. Saving with no text removes the slide's note. Notes can be in any language; Arabic is typed and shown right to left. They are saved as UTF-8. The View menu chooses which notes are shown. Text notes support **bold**, *emphasis*, lists and headings. To make PDF notes pages, add this to your Beamer preamble:

```
\setbeameroption{show notes on second screen=right}
```

## LaTeX studio

Open a `.tex` file, then press **Cmd/Ctrl+E**, the studio button in the toolbar, or **View > LaTeX studio**. The source is on the left, the slide and its notes on the right, and the compile messages along the bottom.

- Typing never rebuilds by itself: press **Compile** (Cmd/Ctrl+B), or **Save** (Cmd/Ctrl+S) with **Rebuild on save** on.
- The keyboard stays with the editor, even after you click a button or the slide.
- **Compile** (Cmd/Ctrl+B) builds now; **Save** (Cmd/Ctrl+S) saves the source.
- Double-click a slide to find its source. Moving the cursor shows the matching slide (**Follow cursor**).
- **Cmd/Ctrl+/** comments out the current or selected lines, or uncomments them if they all are. **Cmd/Ctrl+]** comments and **Cmd/Ctrl+[** uncomments. Change these in Settings.
- The arrows beside the line numbers fold a `\begin{…}` … `\end{…}` block, a section, the preamble or a long `{…}` group; click again (or the "⋯ N lines" label) to open it. A green bar marks the block the cursor is in.
- The panel at the bottom holds problems, packages and the full log; errors come first, then warnings (which do not stop the build). Drag its top edge to resize it.
- Drag the edge between the source and the preview to make either wider. Double-click it to split them half and half again.
- **Check packages**, also in the Tools menu, lists anything your file needs that is missing, and how to get it. **Settings > Required LaTeX packages** shows the same list.
- You can also keep editing in your own LaTeX editor: each time you save, the slides rebuild.

TeXora needs TeX Live, MacTeX or MiKTeX installed to compile. It picks pdfLaTeX, XeLaTeX or LuaLaTeX by itself, or you can choose one. PDF presentations need nothing else.

## Animations and videos

Animations made with the LaTeX **animate** package play on the slide, as in Adobe Acrobat. Those set to `autoplay` start when their slide is shown and stop when you move on; `loop` and `palindrome` work too, at the animation's own speed. Click an animation to play or pause it. In the presenter view, the bar under it has first, previous, play/pause, next and last frame buttons, and the audience sees the same frame.

Videos and GIFs can also play **inside the slide**. GIFs play by themselves; **MP4 playback uses VLC or ffmpeg installed on your computer** (ffmpeg plays inside the slide, VLC in its own window; choose in Settings > Video, which has a Test button). TeXora contains no video decoder and never installs one; when a video needs a player and none is found, it says so, with Get VLC, Get ffmpeg and Copy install command. A video's sound plays with it through ffplay, which comes with ffmpeg; with VLC only, VLC plays the sound in its own window (Settings > Video > Play sound; the `mute` option keeps one clip silent, in VLC too). Write `\usepackage{texoravideo}` and `\includevideo[width=0.5\textwidth]{clip.mp4}` (TeXora finds the package by itself). A second optional argument takes `autoplay`, `loop`, `posterat=25` or `poster=cover.png`. The video must be in the `.tex` file's folder or a folder inside it; if it is in a folder, write the folder name too, as in `{videos/clip.mp4}`. When compiling, TeXora makes one poster per video in a `texora-video` folder, so every PDF viewer shows the poster; in TeXora a click plays or pauses the clip and another slide stops it. Files that are not videos, files outside the presentation's folder, and videos not found show a message over the poster.

**AVIF, WebP, JPEG XL, GIF, TIFF, BMP and HEIC/HEIF pictures** work too: write `\usepackage{texoraimage}` and `\includeimage[width=0.5\linewidth]{images/photo.avif}` (the options are those of `\includegraphics`; PNG, JPEG and PDF work as well). Before compiling, TeXora converts each such picture to a JPEG or PNG in a `texora-images` folder. AVIF, WebP, JPEG XL, GIF, TIFF and BMP are decoded inside TeXora itself, so nothing needs to be installed. A GIF shown with `\includeimage` is a still picture, its first frame; to play it in the slide, use `\includevideo{loop.gif}` instead. HEIC/HEIF uses the patented HEVC format, so TeXora contains no decoder for it and uses one on your computer (built into macOS; elsewhere libheif, ImageMagick or ffmpeg). TeXora also puts `texoraimage.sty` beside the presentation: keep it and the `texora-images` folder with the `.tex` file and the document compiles in any LaTeX editor; a picture not yet converted shows as a framed box with its name, never an error.

**Using another LaTeX editor.** Open the presentation in TeXora once: it puts `texoravideo.sty`, `texoraimage.sty` and `accessgate.sty` beside the `.tex` file and prepares the `texora-video` and `texora-images` folders. Keep these with the `.tex` file (also on Overleaf) and the document compiles in any editor without errors; a video or picture not prepared yet shows as a box with its name.

**Accessibility.** Give pictures `alt={...}` (or `artifact` for decoration) and videos `alt={...}` with `caption={...}`, `transcript={...}` or `transcriptfile=...`; wrap other moving content in `\AccFigure{description}{...}`. **Tools > Check accessibility** lists what screen readers still need, line by line with its WCAG criterion, and **Build tagged copy** makes a tagged copy (`name.acc.pdf`) without changing your file. Beamer slides get a tagged copy through the `ltx-talk` class (TeX Live 2026), without their theme and notes. The accessibility button (a person in a circle, beside Search, Analytics and Settings) opens the **WCAG checker**: it checks the open PDF, any PDF, and its LaTeX source against WCAG 2.2 and PDF/UA, lists what fails, what to check by hand and what passes, and goes to the page or the line of each issue.

Video clips added with `\movie` (multimedia) or `\includemedia` (media9) show a play button on your screen. Click the clip to play it in your computer's video player; clips set to start by themselves open when their slide is shown while the audience window is open. Keep a `\movie` file in the same folder as the presentation, or in a folder inside it; only video, sound and GIF files are opened.

## AI assistant

Press **A** to open it. The line under its title says which slide it sees. Under **AI brain**, every brain is listed: Claude Code, Codex CLI (GPT), Gemini CLI, Ollama (offline), and the Claude, OpenAI and Gemini APIs. Press **Test** to try one and **Use** to switch to it; the one in use says **In use**. Anything missing shows how to get it. The offline coach works with no account and reports timing, notes and crowded slides.

The assistant never changes a file by itself. Notes it writes come as a **Proposed notes** card: **Replace notes**, **Add below**, **Edit first** or **Dismiss**. They are saved like notes you write, in the slide's `\note{}` for a `.tex` presentation. Slide changes work the same way: a card shows the lines removed and added, **Apply to slide** puts it into the source and rebuilds, **Edit first** opens it in the LaTeX studio to adjust before saving, and **Dismiss** drops it. Both kinds can be turned off under **What the assistant may do**. In the question box, **Enter** sends and **Shift+Enter** starts a new line. Each presentation keeps its own chats: the latest comes back when you open it again, and **Chats** lists them. **See what is sent** shows exactly what a question sends: the text and notes of every slide, what is on screen, and the conversation. Slide text and notes are shared only when you ask something, and never with Ollama.

## After the talk

**Analytics (Y)** shows the time spent on each slide, what stands out, and how the run compares with the previous one. Questions you marked are counted here too.

## Updates

TeXora looks for a new version when it starts and every few hours while it stays open. When one is out, a notice appears in the lower right corner by itself: **See what's new** shows what changed and a download for this computer, **Later** hides it until TeXora starts again, and **Skip this version** hides it until an even newer one comes out. A dot on the **?** button stays either way. The notice never appears while the audience window is open. Choose **Check for updates** in the **?** menu to ask at any time. You can turn the automatic look off in **Settings**.

## Keyboard shortcuts

Every shortcut is listed in **Settings**. Click one, then press the new key to change it.
