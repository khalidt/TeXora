<p align="center">
  <img src="assets/icon.png" alt="TeXora icon" width="112">
</p>

<h1 align="center">TeXora</h1>

<p align="center">
  A presenter for <span> L<sup>A</sup>T<sub>E</sub>X </span> Beamer and PDF slides:<br>
  private notes, a teleprompter, audience screen, live LaTeX editor, rehearsal analytics, an AI assistant, animation and video.<br>
</p>

<p align="center">
  <a href="https://github.com/khalidt/TeXora/releases/latest"><img src="https://img.shields.io/github/v/release/khalidt/TeXora?color=0969DA" alt="Latest release"></a>
  <a href="https://github.com/khalidt/TeXora/releases"><img src="https://img.shields.io/github/downloads/khalidt/TeXora/total?color=1A7F37" alt="Downloads, all releases"></a>
  <a href="LICENSE"><img src="https://img.shields.io/static/v1?label=license&amp;message=PolyForm%20Noncommercial%201.0.0&amp;color=9A6700" alt="License: PolyForm Noncommercial 1.0.0"></a>
</p>

<p align="center">
  <!-- Desktop platforms -->
  <a href="https://github.com/khalidt/TeXora/releases/latest"><img src="https://img.shields.io/badge/macOS-000000?logo=apple&logoColor=white" alt="macOS"></a>
  <a href="https://github.com/khalidt/TeXora/releases/latest"><img src="https://custom-icon-badges.demolab.com/badge/Windows-0078D6?logo=windows11&logoColor=white" alt="Windows"></a>
  <a href="https://github.com/khalidt/TeXora/releases/latest"><img src="https://img.shields.io/badge/Linux-DEB-A81D33?logo=debian&logoColor=white" alt="DEB"></a>
  <a href="https://github.com/khalidt/TeXora/releases/latest"><img src="https://img.shields.io/badge/Linux-RPM-EE0000?logo=redhat&logoColor=white" alt="RPM"></a>
  <a href="https://github.com/khalidt/TeXora/releases/latest"><img src="https://img.shields.io/badge/Linux-AppImage-2C3E50?logo=linux&logoColor=white" alt="AppImage"></a>
  <a href="https://www.latex-project.org"><img src="https://img.shields.io/badge/LaTeX-008080?logo=latex&logoColor=white" alt="LaTeX"></a>
</p>

<p align="center">
  <a href="https://github.com/khalidt/TeXora"><img src="https://img.shields.io/badge/editor-live%20LaTeX-2e7d32?labelColor=3a3a3a" alt="Live LaTeX editor"></a>
  <img src="https://img.shields.io/static/v1?label=slides&amp;message=Beamer%20%7C%20PDF&amp;color=008080" alt="Slides: Beamer and PDF">
  <img src="https://img.shields.io/static/v1?label=rehearsal&amp;message=analytics&amp;color=0969DA" alt="Rehearsal analytics">
  <img src="https://img.shields.io/static/v1?label=animations&amp;message=animate%20package&amp;color=0969DA" alt="Animations: animate package">
  <img src="https://img.shields.io/static/v1?label=video&amp;message=MP4%20%7C%20M4V%20%7C%20MOV%20%7C%203GP%20%7C%20MKV%20%7C%20WebM%20%7C%20AVI%20%7C%20OGV%20%7C%20FLV%20%7C%20MPG%20%7C%20MPEG%20%7C%20TS%20%7C%20WMV&amp;color=0969DA" alt="Video formats: MP4, M4V, MOV, 3GP, MKV, WebM, AVI, OGV, FLV, MPG, MPEG, TS, WMV">
  <br>
  <img src="https://img.shields.io/static/v1?label=images&amp;message=PNG%20%7C%20JPEG%20%7C%20GIF%20%7C%20PDF%20%7C%20EPS%20%7C%20AVIF%20%7C%20WebP%20%7C%20HEIC%2FHEIF%20%7C%20JPEG%20XL%20%7C%20TIFF%20%7C%20BMP&amp;color=blue" alt="Supported image formats: PNG, JPEG, GIF, PDF, EPS, AVIF, WebP, HEIC/HEIF, JPEG XL, TIFF, BMP">
  <img src="https://img.shields.io/static/v1?label=accessibility&amp;message=WCAG%202.2%20and%20PDF%2FUA%20checks&amp;color=0969DA" alt="Accessibility: WCAG 2.2 and PDF/UA checks">
</p>

<p align="center">
  <a href="https://github.com/khalidt/TeXora/releases/latest"><b>Download</b></a> ·
  <a href="#features">Features</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#presenting">Presenting</a> ·
  <a href="#teleprompter">Teleprompter</a> ·
  <a href="#writing-slides-in-latex">LaTeX</a> ·
  <a href="#animations-videos-and-pictures">Media</a> ·
  <a href="#accessibility">Accessibility</a> ·
  <a href="#ai-assistant">AI assistant</a> ·
  <a href="#keyboard-shortcuts">Shortcuts</a>
</p>

<p align="center">
  <img src="screenshots/tour.gif" alt="A tour of TeXora 1.8: Home, the template picker with accessible slides and tagged documents, presenter view with the timer and the reading guide on the notes, the teleprompter scrolling the notes while the slide follows, then in dark, drawing on a large slide, LaTeX studio with folding, the studio's accessibility findings and a jump to the line, the WCAG checker on the PDF and on its tagged copy, an MP4 video, a GIF and animate animations playing inside slides, analytics, contents and settings" width="760">
</p>

TeXora shows the speaker the notes, the current and next slide and the time, while the audience sees
only the slide. It opens PDF files and LaTeX Beamer sources; a `.tex` file is compiled on opening and
can be edited in the built-in LaTeX studio or in any other editor.

## Features

|                          |                                                                                                                                                  |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Presenter view**       | Notes, current and next slide, overlay step, elapsed time, pace against a set duration, and a clock. Large-slide and split views.                |
| **Audience window**      | Fullscreen on a projector or second display (F5). Black screen, whiteboard and freeze.                                                           |
| **Speaker notes**        | From Beamer notes pages, `\note{}`, `.pdfpc` files or a Markdown file; edited in the app, in any language. A reading guide marks your line (Down/Up). |
| **Teleprompter**         | The whole talk's notes as one script that scrolls by itself: play and pause, speed, slides that follow the script, dark or any colours ([see it](#teleprompter)). |
| **LaTeX studio**         | Source editor with code folding and block guides, beside a slide and notes preview; errors and warnings listed apart; SyncTeX links.             |
| **LaTeX Beamer**         | Compiles with pdfLaTeX, XeLaTeX or LuaLaTeX, chosen from `% !TEX program` or the packages used. Rebuilds when the file is saved in any editor.   |
| **Templates**            | Fifteen ready-to-edit files: themes, animated and media slides, accessible slides and tagged documents ([list](#quick-start)).                   |
| **Animations and video** | `animate` package animations, GIFs and video clips play inside the slide ([see it](#animations)); video uses an installed ffmpeg or VLC.        |
| **Modern pictures**      | AVIF, WebP, JPEG XL, GIF, TIFF, BMP (built-in decoders) and HEIC/HEIF pictures with `\includeimage`; still compiles in other editors ([how](#pictures)). |
| **Accessibility**        | A source check and a WCAG 2.2 checker that point to the line or page of each issue, and tagged PDF copies of Beamer slides ([more](#accessibility)). |
| **Drawing and pointing** | Pen, highlighter, eraser, laser pointer and zoom to an area. Ink is kept per slide.                                                              |
| **Navigation**           | Contents, bookmarks, question marks and full-text search in a sidebar. Tabs for several presentations.                                           |
| **Rehearsal analytics**  | Time on each slide for every rehearsal, compared with the previous one.                                                                          |
| **AI assistant**         | Explains slides, drafts notes, lists likely questions and finds weak spots, with Claude, GPT, Gemini or an offline model; plus an offline coach ([more](#ai-assistant)). |
| **Tools**                | Required-package check, configurable shortcuts, a system check, a command-line interface and update notices.                                     |

## Download and install

Each system has an installer and a portable package in the [latest release](https://github.com/khalidt/TeXora/releases/latest).

| System                                 | Installer                                | Portable                              |
| -------------------------------------- | ---------------------------------------- | ------------------------------------- |
| macOS, Apple silicon (M1 and later)    | `TeXora-<version>-mac-arm64.dmg`         | `…-mac-arm64.zip`                     |
| macOS, Intel                           | `TeXora-<version>-mac-x64.dmg`           | `…-mac-x64.zip`                       |
| Windows 10 and 11 (x64)                | `TeXora-<version>-windows-x64-setup.exe` | `…-windows-x64.zip`                   |
| Debian, Ubuntu and derivatives (x64)   | `TeXora-<version>-linux-x64.deb`         | `…-linux-x64.tar.gz`                  |
| Debian, Ubuntu and derivatives (arm64) | `TeXora-<version>-linux-arm64.deb`       | `…-linux-arm64.tar.gz`                |
| Fedora, RHEL, openSUSE (x64)           | `TeXora-<version>-linux-x64.rpm`         | `…-linux-x64.tar.gz`                  |
| Fedora, RHEL, openSUSE (arm64)         | `TeXora-<version>-linux-arm64.rpm`       | `…-linux-arm64.tar.gz`                |
| Any Linux, nothing installed (x64)     |                                          | `…-linux-x64.AppImage`                |
| Any Linux, nothing installed (arm64)   |                                          | `…-linux-arm64.AppImage`              |

- **macOS**: open the `.dmg` and drag **TeXora** to **Applications**. macOS asks for confirmation the
  first time; see [First launch on macOS](#first-launch-on-macos).
- **Windows**: run the setup program. It installs per user without administrator rights (or for all
  users), adds Start menu and "Open with" entries for PDF and `.tex` files, and can be removed from
  *Installed apps*. Windows may warn about an unknown publisher.
- **Linux**: install the package for your distribution, then start **TeXora** from the menu or run
  `texora`:
  - Debian, Ubuntu: `sudo apt install ./TeXora-<version>-linux-x64.deb`
  - Fedora, RHEL: `sudo dnf install ./TeXora-<version>-linux-x64.rpm`
  - openSUSE: `sudo zypper install ./TeXora-<version>-linux-x64.rpm`
  - Any distribution, nothing installed: `chmod +x TeXora-<version>-linux-x64.AppImage`, then open it.
    If it reports that FUSE is missing, install `libfuse2` (or `fuse`), or run it with
    `--appimage-extract-and-run`.
  - The `.tar.gz` runs from any folder with `./TeXora`.

  All need glibc 2.31 or newer (Ubuntu 20.04, Debian 11, Fedora 32 or later) and an X11 or Wayland
  desktop. Updates offer the same kind of package you installed.

**Requirements.** Presenting PDF files needs nothing else: each package includes the PDF engine.

| To                                                 | Install                                                                                                                           |
| -------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| Present `PDF` files                                | nothing                                                                                                                           |
| Compile `.tex` files                               | A TeX distribution: **MacTeX** (macOS), **MiKTeX** or TeX Live (Windows), **TeX Live** (Linux)                                    |
| Play MP4 and other videos                          | **ffmpeg** (plays inside the slide, with sound through ffplay) or **VLC** (plays in its own window). Optional; GIFs need neither. |
| Use AVIF, WebP, JPEG XL, GIF, TIFF or BMP pictures | Nothing: TeXora decodes them itself.                                                                                              |
| Use HEIC/HEIF pictures                             | Nothing on macOS (built-in `sips`). Elsewhere **libheif** (`heif-dec`), **ImageMagick** or ffmpeg.                                |

Every release file is listed with its checksum in `SHA256SUMS.txt`; `VALIDATION.txt` records how each
file was tested.

### First launch on macOS

TeXora is signed *ad hoc* rather than with an Apple Developer ID, so macOS blocks the first launch.

<details>
<summary>Steps to open TeXora the first time</summary>
<br>

**macOS 15 Sequoia and later**

1. Open **TeXora** and click **Done** on the warning.
2. Open **System Settings > Privacy & Security**.
3. In the **Security** section, find the entry for TeXora and click **Open Anyway**.
4. Confirm with the password or Touch ID.

**macOS 14 Sonoma and earlier**: right-click (or Control-click) TeXora in Applications, choose
**Open**, then **Open** again.

**Terminal** (any version): remove the download mark.

```sh
xattr -dr com.apple.quarantine /Applications/TeXora.app
```

This is needed only once.

</details>

## Quick start

1. Start TeXora. **Home** lists recent files and ways to begin.
2. Choose **New LaTeX presentation**, **Open PDF presentation** or **Open LaTeX project**, pick a
   recent file, or drop a file on the window. **Try the sample lecture** opens a complete example talk.
3. A `.tex` file is compiled on opening. Edit it in the **LaTeX studio** (Cmd/Ctrl+E) or in another
   editor.
4. Press **F5** to open the audience window, then move through the slides with the **Right** and
   **Left** arrow keys or **Space**. **Down** and **Up** move a reading guide along the notes.

Each presentation opens in its own tab, with its own position, ink and timer. Every button shows its
name and shortcut on hover.

<details>
<summary><b>Templates</b> for new LaTeX presentations</summary>
<br>

Each template is a complete file, ready to edit: Beamer slides with speaker notes, accessible slides,
and tagged documents to test in any LaTeX editor.

| Template                                                    | Contents                                                                                   |
| ----------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| Classic Green, Midnight, Minimal White, Conference, Sunrise | Static themes                                                                              |
| Motion Lab                                                  | Animations drawn with TikZ                                                                 |
| Flipbook                                                    | The frames of a GIF and charts that grow                                                   |
| Media Studio                                                | A video clip and charts that draw themselves                                               |
| Video Guide                                                 | `\includevideo` explained slide by slide, with a video and a GIF playing inside the slides |
| Accessible Lecture                                          | High contrast; alt text, decoration, described drawings, tables, links, maths, language    |
| Accessible Media                                            | A video and a GIF with alt text, a caption, a transcript in the slides and one in a file   |
| Accessible Motion                                           | Described animations with pause buttons, click-by-click steps, a one-line still version    |
| Tagged Slides                                               | Slides tagged directly by LaTeX with the `ltx-talk` class (TeX Live 2026)                  |
| Tagged Article (not slides)                                 | An article LaTeX tags for screen readers, with nothing from TeXora: any editor             |
| Media Handout (not slides)                                  | A tagged handout with a video, a GIF, a picture and an animation, packages beside it       |

The templates with pictures and clips save them in a `media` folder beside the new file. The
accessible ones follow their own advice: **Tools > Check accessibility** finds nothing to fix in them.
Media Handout also gets `texoravideo.sty`, `texoraimage.sty` and `accessgate.sty` beside it, so the
folder compiles in Overleaf, TeXstudio or VS Code as it is.

</details>

## Presenting

### Presenter screen

The left panel holds the speaker notes; the right panel shows the current slide (what the audience
sees) and the next slide. The timer, slide number and sections bar run along the bottom.

<details>
<summary>Areas of the presenter screen</summary>
<br>

| Area                  | Content                                                                                                                                                        |
| --------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Top row**           | Open files; readiness (displays, duration, notes) or, while presenting, what the audience sees; the time of day; **Present**, which opens the audience window. |
| **Notes**             | Speaker notes for the slide on screen. Scroll or pinch to change the text size.                                                                                |
| **Current slide**     | What the audience sees.                                                                                                                                        |
| **Next slide**        | The next slide or overlay step.                                                                                                                                |
| **Timer**             | Elapsed time (click to pause or resume), talk duration (click to set), and play, pause and stop buttons.                                                       |
| **Previous and next** | One step back or forward, with the slide number and overlay step.                                                                                              |
| **Sections**          | The talk's sections in their colours, sized by number of slides. A black line marks the position; ribbons mark bookmarks. Click a section to go there.         |
| **Pace**              | Time left, or time ahead, behind or over. When behind, a button offers to skip slides to recover the time.                                                     |

**Large slide** view (**N**) shows the slide across the main panel with the drawing tools beside it.
Drag the dividers to resize panels; **View > Fit all panels automatically** resets them.

</details>

### Audience window

- **F5** opens the audience window, fullscreen on a second display; on a single display, **F11**
  makes it fullscreen. A projector or TV plugged in while TeXora is open is found within a few
  seconds; **Present > Audience screen** lists the displays.
- **Settings > Audience screen** (also under **Present > Audience screen**): **Detect displays
  automatically** and how often to look; **Fit** (the whole slide, bands at the sides), **Fill** (the
  whole screen, slide edges trimmed) or **Stretch** when the slide's shape differs from the screen's;
  and **High resolution**, the screen's own pixels up to 4K.
- A 4:3 slide on a 16:9 TV shows bands with **Fit**. For slides that fill a widescreen display, use
  `\documentclass[aspectratio=169]{beamer}`.
- **B** blanks the screen, **W** shows a whiteboard, **F** freezes the audience view.
- Ink, the laser pointer and zoom appear on the audience screen as they are used.

### Speaker notes

Notes come from Beamer notes pages (`\setbeameroption{show notes on second screen=right}`), from
`\note{...}` in the source, from a `.pdfpc` file, or from a Markdown notes file beside the
presentation. **Edit notes** (**E**) edits them in place; **Cmd/Ctrl+Enter** saves and **Esc** cancels. Clicking
outside the notes box finishes too, asking **Save**, **Don't save** or **Keep editing** if you changed them.

**Reading guide**: **Down** marks the next line of the notes and **Up** the one before, so you can
follow where you are while you talk. It works on Beamer notes pages too, where it skips the header
and the small picture of the slide. It never changes the slide; a new slide starts without it.

<details>
<summary>Where notes are saved, formatting and languages</summary>
<br>

| Opened file          | Notes saved in                                                                                                            |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| `Lecture.pdf`        | `Lecture.note.md` in the same folder                                                                                      |
| `Thesis defense.tex` | `Thesis defense.tex`, as `\note{...}` in each frame (or `Thesis defense.note.md` with **Also save in the .tex file** off) |

- **PDF**: keep the `.note.md` file with the PDF when moving or sharing it. Each slide has a
  `## Slide N` heading; the file can also be written in any text editor. Files named
  `Lecture.notes.md` by earlier versions are still read and renamed on the next save.
- **LaTeX**: the source is the single place for notes, so the presenter and the studio always agree.
  A note saved in the presenter is written into the frame's `\note{...}`, shows at once, and the
  slides rebuild. **Settings > Speaker notes** shows where the current notes are stored.
- **Formatting**: Markdown `**bold**`, `*emphasis*`, `- lists` and `# headings`; in a `.tex` file
  these become `\textbf`, `\emph` and lists. Clearing all text removes the slide's note.
- **Languages**: any language and emoji, using the computer's fonts. Arabic and Hebrew are laid out
  right to left while typing and when shown. Notes are saved as UTF-8; UTF-16 and older encodings are
  read.

</details>

### Teleprompter

<p align="center">
  <img src="screenshots/teleprompter.gif" alt="The teleprompter view: the talk's notes scroll by themselves past a reading line, the current slide moves on when the script reaches the next slide's notes, and the view switches to light text on a dark background" width="760"><br>
  <sub>The script scrolls by itself, the slide follows it, and <b>Dark</b> switches to light text on a dark background.</sub>
</p>

The teleprompter shows the whole talk's notes as one script in large text that scrolls smoothly by
itself, with the current and next slide beside it and the timer and sections below. Open it with its
button beside the presenter's (<img src="screenshots/icons/teleprompter.png" width="20" alt="Teleprompter">),
with **View > Teleprompter**, or with **K**, which also starts it.

| Control           | What it does                                                                                              | Key       |
| ----------------- | --------------------------------------------------------------------------------------------------------- | --------- |
| **Play / Pause**  | Starts and stops the scrolling                                                                            | K         |
| **Back**          | Brings the notes of the slide on show back to the reading line                                            |           |
| **Speed**         | 1 to 10, to match your reading pace; remembered                                                           | [ and ]   |
| **Follow slides** | When the script reaches the next slide's notes, that slide comes on show, for the audience too (on at first) |           |
| **Dark**          | Light text on a dark background; click again for dark text on light                                       |           |
| **Background**, **Text** | Pick any colours; remembered                                                                       |           |

A band marks the reading line; between slides the script moves quickly past the blank space to the
next slide's first line. **Band follows lines** puts the band on the line being read instead. Moving to another slide brings its notes
to the reading line. The
wheel, or **Down** and **Up**, move the script by hand, and Cmd/Ctrl with the wheel changes the text
size. The notes come from the source, the `.note.md` file or the text of Beamer notes pages.

### Toolbar

The second row of buttons acts on the open presentation: views, the audience screen, notes, drawing,
zoom and navigation.

<details>
<summary>All toolbar buttons</summary>
<br>

**Views**

| Button                                                                       | Name                  | Action                                            | Key        |
|:----------------------------------------------------------------------------:| --------------------- | ------------------------------------------------- | ---------- |
| <img src="screenshots/icons/presenter.png" width="24" alt="Presenter">       | Presenter             | Notes with the current and next slide             |            |
| <img src="screenshots/icons/teleprompter.png" width="24" alt="Teleprompter"> | Teleprompter          | The notes as a script that scrolls by itself      | K          |
| <img src="screenshots/icons/large-slide.png" width="24" alt="Large slide">   | Large slide           | A large current slide with notes beside it        | N          |
| <img src="screenshots/icons/split.png" width="24" alt="Split">               | Slide and notes split | Slide and notes side by side, with the next slide | S          |
| <img src="screenshots/icons/overview.png" width="24" alt="Overview">         | Slide overview        | Every slide at a glance; click one to go there    | O          |
| <img src="screenshots/icons/studio.png" width="24" alt="LaTeX studio">       | LaTeX studio          | Edit the `.tex` source beside the slide           | Cmd/Ctrl+E |

**Audience screen**

| Button                                                                      | Name            | Action                                                           | Key |
|:---------------------------------------------------------------------------:| --------------- | ---------------------------------------------------------------- | --- |
| <img src="screenshots/icons/audience.png" width="24" alt="Audience window"> | Audience window | Slides in their own window, fullscreen on a second display       | F5  |
| <img src="screenshots/icons/black.png" width="24" alt="Black screen">       | Black screen    | Blanks the audience screen; press again to restore               | B   |
| <img src="screenshots/icons/whiteboard.png" width="24" alt="Whiteboard">    | Whiteboard      | A white page to draw on                                          | W   |
| <img src="screenshots/icons/freeze.png" width="24" alt="Freeze">            | Freeze          | Holds the audience on this slide while the presenter moves ahead | F   |

**Notes**

| Button                                                                   | Name       | Action                               | Key            |
|:------------------------------------------------------------------------:| ---------- | ------------------------------------ | -------------- |
| <img src="screenshots/icons/edit-notes.png" width="24" alt="Edit notes"> | Edit notes | Opens this slide's notes for editing | E              |
| <img src="screenshots/icons/save-notes.png" width="24" alt="Save notes"> | Save notes | Saves the edited notes               | Cmd/Ctrl+Enter |
| <img src="screenshots/icons/cancel-notes.png" width="24" alt="Cancel">   | Cancel     | Discards the changes                 | Esc            |

**Drawing and pointing**

| Button                                                                     | Name          | Action                                            | Key        |
|:--------------------------------------------------------------------------:| ------------- | ------------------------------------------------- | ---------- |
| <img src="screenshots/icons/pointer.png" width="24" alt="Pointer">         | Pointer       | Normal pointer; click to advance                  | V          |
| <img src="screenshots/icons/pen.png" width="24" alt="Pen">                 | Pen           | Draws on the slide, also on the audience screen   | D          |
| <img src="screenshots/icons/highlighter.png" width="24" alt="Highlighter"> | Highlighter   | A wide, transparent stroke                        | H          |
| <img src="screenshots/icons/laser.png" width="24" alt="Laser pointer">     | Laser pointer | A bright dot with a short trail                   | L          |
| <img src="screenshots/icons/eraser.png" width="24" alt="Eraser">           | Eraser        | Removes the strokes it touches                    | X          |
| <img src="screenshots/icons/zoom-area.png" width="24" alt="Zoom to area">  | Zoom to area  | Drag a box to enlarge that part for everyone      | Z          |
| <img src="screenshots/icons/undo.png" width="24" alt="Undo ink">           | Undo ink      | Removes the last stroke                           | Cmd/Ctrl+Z |
| <img src="screenshots/icons/colour.png" width="24" alt="Colour">           | Colour        | Ink colour, or laser colour while the laser is on |            |

Ink stays with each slide. **C** clears the ink on the current slide.

**Zoom**

| Button                                                               | Name        | Action                                                            | Key |
|:--------------------------------------------------------------------:| ----------- | ----------------------------------------------------------------- | --- |
| <img src="screenshots/icons/zoom-out.png" width="24" alt="Zoom out"> | Zoom out    | Makes the slide smaller                                           | -   |
| <img src="screenshots/icons/zoom-in.png" width="24" alt="Zoom in">   | Zoom in     | Enlarges the slide; the wheel or a pinch zooms around the pointer | +   |
| <img src="screenshots/icons/fit.png" width="24" alt="Fit to page">   | Fit to page | Shows the whole slide                                             | 0   |

**Navigation**

| Button                                                               | Name        | Action                         | Key          |
|:--------------------------------------------------------------------:| ----------- | ------------------------------ | ------------ |
| <img src="screenshots/icons/first.png" width="24" alt="First slide"> | First slide | Goes to the start              | Home         |
| <img src="screenshots/icons/previous.png" width="24" alt="Previous"> | Previous    | One step back                  | Left         |
| <img src="screenshots/icons/next.png" width="24" alt="Next">         | Next        | The next overlay step or slide | Right, Space |
| <img src="screenshots/icons/last.png" width="24" alt="Last slide">   | Last slide  | Goes to the end                | End          |

Click the slide number between **Previous** and **Next** to type a slide number. **Shift+Right** and
**Shift+Left** skip whole slides; **Backspace** returns to the previous position.

**Top right**

| Button                                                                 | Name                   | Action                                                                    | Key        |
|:----------------------------------------------------------------------:| ---------------------- | ------------------------------------------------------------------------- | ---------- |
| <img src="screenshots/icons/bookmark.png" width="24" alt="Bookmark">   | Bookmark               | Marks the slide in its section's colour                                   | M          |
| <img src="screenshots/icons/question.png" width="24" alt="Question">   | Question               | Records a question on this slide, counted in Analytics                    | Q          |
| <img src="screenshots/icons/contents.png" width="24" alt="Contents">   | Contents and bookmarks | Sidebar with sections, bookmarks and questions                            | T          |
| <img src="screenshots/icons/search.png" width="24" alt="Search">       | Search                 | Finds text in slides and notes                                            | Cmd/Ctrl+F |
| <img src="screenshots/icons/analytics.png" width="24" alt="Analytics"> | Analytics              | Time spent on each slide                                                  | Y          |
| <img src="screenshots/icons/assistant.png" width="24" alt="AI assistant"> | AI assistant        | Coach, questions and drafts for this talk, in a sidebar on the right      | A          |
| <img src="screenshots/icons/settings.png" width="24" alt="Settings">   | Settings               | Text size, LaTeX, packages, video, notes, updates and shortcuts           | Cmd/Ctrl+, |
| <img src="screenshots/icons/help.png" width="24" alt="Help">           | Help                   | Documentation, system check, command-line tool, shortcuts, updates, About |            |

These buttons open a sidebar on the left, except the AI assistant, which opens on the right; the same
button or the cross closes it.

</details>

### Contents, analytics and settings

- **Contents** (**T**) lists the talk's sections in colour, with bookmarks and questions; **Back to
  where I was** returns to the previous position. A bookmark or question mark can have a note of one or
  more lines, offered just after the mark is added. In Contents it shows its first sentence under the
  mark; a click shows it all or folds it, and a double-click or the note button changes it in a box that
  scrolls and resizes from its corner. Marks and their notes are saved beside the PDF in `<name>.texora.json`.
- **Analytics** (**Y**) times every rehearsal slide by slide, compares it with the previous run and
  exports CSV.
- **Settings** covers text size, the LaTeX engine, required packages, video, notes, updates and every
  keyboard shortcut.
- The **?** menu has **Documentation**, **System check**, **Command-line tool**, **Keyboard
  shortcuts**, **Check for updates** and **About TeXora**.

<details>
<summary>Updates</summary>
<br>

When a new version is published, a notice appears in the lower right corner with **See what's new**,
**Later** and **Skip this version**, and a dot appears on the **?** button. The update box links the
package for the current system and the release page; installing over the existing copy keeps the
settings. **? > Check for updates** checks at any time; **Settings > Updates** turns automatic checks
off. See [CHANGELOG.md](CHANGELOG.md) for the changes in each version.

</details>

## Writing slides in LaTeX

### LaTeX studio

**View > LaTeX studio** (**Cmd/Ctrl+E**) shows the source on the left, the slide and its notes on the
right, and compile messages at the bottom. Typing never saves or rebuilds by itself: **Compile**
(**Cmd/Ctrl+B**) builds the slides, and **Save** (**Cmd/Ctrl+S**) rebuilds when **Rebuild on save** is on.

<details>
<summary>Studio controls and editing</summary>
<br>

| Control             | Action                                                                              |
| ------------------- | ----------------------------------------------------------------------------------- |
| **Compile**         | Saves the source and builds the slides. **Cmd/Ctrl+B**                              |
| **Save**            | Saves the source; rebuilds if **Rebuild on save** is on. **Cmd/Ctrl+S**             |
| **Engine**          | pdfLaTeX, XeLaTeX or LuaLaTeX; **Auto** reads `% !TEX program` or the packages used |
| **Check packages**  | Lists every package, theme and program the file needs, and how to get missing ones  |
| **Rebuild on save** | Rebuilds whenever the file is saved, in the studio or another editor                |
| **Follow cursor**   | Shows the slide for the line under the cursor                                       |
| **Wrap text**       | Wraps long lines at the editor's width                                              |
| **Present**         | Returns to the presenter view                                                       |

- **Folding**: an arrow beside the line numbers folds an environment (`\begin{…}` to `\end{…}`), a
  section up to the next heading of its level, the preamble, or a multi-line `{…}` group such as a long
  `\note`. A folded block shows "⋯ N lines"; the arrow or that label opens it, as does moving the
  cursor into it. The file always keeps every line.
- **Block guide**: a green bar beside the line numbers marks the block containing the cursor; its
  first and last lines are highlighted.
- **Errors and warnings**: the Problems tab counts them separately and lists errors first. Errors stop
  the build; warnings do not. Line numbers are red for errors and orange for warnings.
- The editor keeps the keyboard while the studio is open, so typing never triggers presenter
  shortcuts. Other text fields, such as Search, receive their own input.
- **Cmd/Ctrl+/** comments or uncomments the current or selected lines; **Cmd/Ctrl+]** always comments
  and **Cmd/Ctrl+[** always uncomments.
- Double-click the slide preview to jump to its source. The **<** and **>** buttons move between
  slides; the wheel zooms.
- The bottom panel has **Problems**, **Packages**, **Accessibility** and **Full log** tabs. Click a
  problem to go to its line. Drag the panel's top edge to resize it.
- Drag the divider between source and preview to resize; double-click it to split evenly.
- A file that fails to compile on opening opens in the studio with its problems listed.
- The first time a file is opened, an untouched copy is kept as `<name>.tex.texora-backup`.
- Slide and source links use SyncTeX, included with TeX Live, MacTeX and MiKTeX.

</details>

### Custom classes and themes

Any Beamer presentation works, including custom Beamer classes and themes. LaTeX
builds the slides, so every theme, colour scheme, template and package behaves as in any other editor;
TeXora reads the frames from Beamer's own `.nav` file.

<details>
<summary>What is supported, and the limits</summary>
<br>

- **Own class or theme files**: `\documentclass{acmedeck}` or `\usetheme{Acme}` with `acmedeck.cls` or
  `beamerthemeAcme.sty` in the presentation's folder. The package check counts them as found.
- **Every frame form**: `\begin{frame}…\end{frame}`, the command form `\frame{…}`, and frame
  environments defined around a frame, in the file or in a local `.sty`/`.cls`, for example
  `\newenvironment{customframe}[1]{\begin{frame}[environment=customframe]{#1}}{\end{frame}}`.
  Their `\note{…}`, titles, overlays, folding and slide-to-source links all work.
- **`\againframe{label}`** counts as a slide of its own: it shows the note of the frame it repeats, and
  a note written there goes into that frame.
- **Limits**: frames kept in separate files (`\input`, `\include`) or made by a macro cannot be
  matched to the source one for one. TeXora still presents everything (slides, overlays, PDF notes
  pages and `.note.md` notes), but does not read `\note{…}` from the source and saves edited notes in
  the `.note.md` file, so no note lands on the wrong slide.

</details>

### Using another LaTeX editor

A presentation with TeXora's videos or pictures can be written and compiled in any LaTeX editor
(TeXstudio, VS Code, Overleaf, ...) without errors:

1. **Open the `.tex` file in TeXora once** (or compile it there). TeXora puts `texoravideo.sty`,
   `texoraimage.sty` and `accessgate.sty` beside the file, makes the video posters (`texora-video/`)
   and converts the pictures (`texora-images/`).
2. **Keep those files and folders with the `.tex` file**, also when copying or uploading it (for
   Overleaf, upload them too).
3. Compile in any editor: every video shows its poster and every picture shows. Videos play, and
   presenting works, in TeXora.

Before step 1, copy [`texoravideo.sty`, `texoraimage.sty` and `accessgate.sty`](assets/tex) next to the
`.tex` file by hand. The document then compiles anywhere; a video or picture TeXora has not prepared
yet shows as a box with its file name and a LaTeX warning, never an error. Videos and pictures added
later get their poster or copy the next time TeXora compiles the file. Works with pdfLaTeX, XeLaTeX and
LuaLaTeX.

## Animations, videos and pictures

### Animations

<p align="center">
  <img src="screenshots/media-demo.gif" alt="An MP4 video and an animated GIF playing inside a slide, then two animations made with the LaTeX animate package" width="760"><br>
  <sub>An MP4 video and a GIF playing inside the slide, then two <code>animate</code> package animations.</sub>
</p>

Animations made with the LaTeX `animate` package (`animateinline` or `\animategraphics`) play on the
slide. Click to play or pause; in the presenter view a bar under the animation steps through frames.

<details>
<summary>Supported settings and using a GIF with <code>animate</code></summary>
<br>

| Setting      | Behaviour                                                                           |
| ------------ | ----------------------------------------------------------------------------------- |
| `autoplay`   | Starts when the slide is shown and stops on leaving it; otherwise waits for a click |
| `loop`       | Restarts from the first frame                                                       |
| `palindrome` | Plays forward, then backward                                                        |
| Frame rate   | Follows the source, including changes with `\newframe[rate]`                        |

Other `animate` options are untested. The audience sees the same frame as the presenter.

LaTeX cannot include a `.gif` directly. Split it into pictures with [ffmpeg](https://ffmpeg.org) and
play them with `\animategraphics`, or use `\includevideo` (below), which plays GIFs without splitting.

```sh
mkdir frames
ffmpeg -i anim.gif frames/f%d.png      # add -vf "fps=10,scale=640:-1" to shrink a large GIF
ls frames | wc -l                      # number of frames
```

```latex
\usepackage{animate}
\animategraphics[autoplay,loop,width=0.5\textwidth]{10}{frames/f}{1}{30}   % 30 = number of frames
```

</details>

### Videos

TeXora includes the LaTeX package `texoravideo` and finds it when compiling. GIFs play by themselves;
MP4 and other formats play through ffmpeg or VLC installed on the computer. TeXora contains no video
decoder and never downloads or installs one.

```latex
\usepackage{texoravideo}
\hypersetup{hidelinks}
...
\includevideo[width=0.5\textwidth]{clip.mp4}
\includevideo[height=5cm][loop,autoplay]{media/wave.gif}
```

<details>
<summary>Options, players, sound and safety</summary>
<br>

**Options.** The first optional argument goes to `\includegraphics`. The second takes:

| Option               | Effect                                                              |
| -------------------- | ------------------------------------------------------------------- |
| `autoplay`           | Starts when the slide is shown                                      |
| `loop`               | Restarts at the end                                                 |
| `mute`               | Plays without sound (in the slide and in VLC)                       |
| `posterat=<percent>` | Takes the poster from that point of the clip (default: first frame) |
| `poster=<image>`     | Uses an image as the poster                                         |

**Files.** The video must be in the `.tex` file's folder or a folder inside it, written with its folder:
`{videos/clip.mp4}`. Names may contain spaces and accents, but not `%` or `#`. Before compiling,
TeXora makes one poster per video in a `texora-video` folder, updated only when the clip changes, so
every PDF viewer shows the poster; only TeXora plays the clip.

**Playback.** Click to play or pause; another slide stops the clip, while overlay steps of the same
slide keep it playing. **Settings > Video** chooses the player (Auto, ffmpeg, VLC or Off), each with a
path field and a **Test** button. ffmpeg plays inside the slide; VLC plays in its own window. Without
a player, the clip shows "This video needs VLC or ffmpeg installed on your computer." with **Get VLC**,
**Get ffmpeg** and, on macOS and Linux, **Copy install command**. TeXora only copies the command; it
never runs it.

**Sound.** With ffmpeg, the sound plays through ffplay, part of every ffmpeg install. It starts,
pauses and loops with the picture and stops on leaving the slide. The picture follows the sound's own
clock, so the two stay in sync. **Settings > Video > Play sound** turns sound on or off. GIFs have no
sound. With VLC only (no ffmpeg), VLC plays the sound itself in its own window; **Play sound** and
`mute` apply there too.

**Problems.** A missing file, a file that is not a video, or a path outside the presentation's folder
(absolute paths, `..`, links leading out, web addresses) shows a message over the poster and under
Problems.

**Safety.**

- ffmpeg, ffplay and VLC run as separate programs with an argument list, never through a shell, and
  end when the slide changes.
- ffmpeg and ffplay read only local files (`-protocol_whitelist file`) in real video formats, so a
  playlist or concat list disguised as a video cannot reach other files or the web.
- VLC receives the full path after `--`, and only files whose content is a video.
- The program and its arguments come only from Settings. A presentation, or any file in its folder,
  cannot set them.

</details>

<details>
<summary>Clips that open in an external video player (<code>\movie</code>, media9)</summary>
<br>

Beamer's `\movie` (`multimedia` package) and media9's `\includemedia` show a play button in the
presenter view. A click opens the clip in the system's video player, which can be moved to the
projector; some players start paused.

```latex
\usepackage{multimedia}
\movie[width=4cm,height=2.25cm]{\fbox{Play}}{clip.mp4}
```

- A media9 clip set to `activate=pageopen` opens when its slide is shown while the audience window is
  open.
- Keep a `\movie` file in the presentation's folder, or in a folder inside it. Only video, sound and GIF
  files open (`.mp4`, `.m4v`, `.mov`, `.webm`, `.mkv`, `.avi`, `.flv`, `.mp3`, `.wav`, `.m4a`, `.gif`);
  a path outside the presentation's folder is not followed. Clips embedded by media9 are extracted by TeXora.
- `\movie[externalviewer]`, `\href{run:...}` and `\href{file:...}` links are not opened.
- These clips do not play inside the slide; use `\includevideo` for that.

</details>

### Pictures

pdfLaTeX, XeLaTeX and LuaLaTeX cannot read **AVIF**, **WebP**, **JPEG XL**, **GIF**, **TIFF**, **BMP** or
**HEIC/HEIF** pictures. With TeXora's package `texoraimage`, they work like any other picture, and the
document still compiles in other LaTeX editors.

```latex
\usepackage{texoraimage}
...
\includeimage[width=0.5\linewidth]{images/photo.heic}
\includeimage[height=3cm]{logo.webp}
```

The options are those of `\includegraphics`. PNG, JPEG, PDF and EPS pictures go straight to
`\includegraphics`, so `\includeimage` can be used for every picture. A GIF shown with `\includeimage`
is a still picture, its first frame; to play it in the slide, use `\includevideo{loop.gif}` from
`texoravideo` instead.

<details>
<summary>How it works, other editors, converters and safety</summary>
<br>

**In TeXora.** Before LaTeX runs, each such picture is converted to a JPEG
(a PNG when it has transparency, which is kept) in a `texora-images` folder beside the presentation,
at most 2400 pixels on its longer side. LaTeX includes that copy. A copy is made again only when its
picture changes; copies no longer used are removed.

**In other LaTeX editors.** TeXora puts `texoraimage.sty` beside the presentation. Keep it and the
`texora-images` folder with the `.tex` file (for example when uploading to Overleaf), and the document
compiles everywhere with every picture. A picture that has not been converted yet shows as a framed
box with its file name and a LaTeX warning, never an error.

**Decoders.** Royalty-free formats are decoded inside TeXora, in pure Rust; nothing needs to be
installed:

| Format | Decoder |
|---|---|
| WebP, GIF (first frame), TIFF, BMP | the [`image`](https://crates.io/crates/image) crate |
| JPEG XL | [`jxl-oxide`](https://crates.io/crates/jxl-oxide) |
| AVIF | [`avif-decode`](https://crates.io/crates/avif-decode) with [`rav1d`](https://github.com/memorysafety/rav1d), the memory-safe Rust port of dav1d, built without its assembly |

**HEIC/HEIF** pictures use HEVC, which is covered by active patents, so TeXora contains no decoder for
them. It uses one already on the computer, in this order, and skips any that fails: `heif-dec` or
`heif-convert` (libheif), `sips` (built into macOS), `magick` (ImageMagick), then the ffmpeg set in
**Settings > Video**. The same converters stand in if a built-in decoder cannot read an unusual file.

**Problems** (warnings under Problems, with the line; the slides still build): a missing picture, a file
whose first bytes are not that format, an unsupported format, a path outside the presentation's
folder, or no HEIC converter on the computer.

**Safety.** Only files inside the presentation's folder are used, only when their first bytes really
are that format. Converters get full paths as separate arguments, never through a shell; ImageMagick is
told the format so it uses only that reader, and ffmpeg reads local files only.

</details>

## Accessibility

TeXora helps make presentations usable with screen readers, in three layers that each work alone, in
any editor and engine: a **registry** of what each command needs (data), the **`accessgate`** LaTeX
package (adds tags only where tagging is on), and **checking**. The full guide, with every kind of
content and what it becomes in the tagged PDF, is [Accessible.md](Accessible.md); step-by-step recipes
are in [how-to.md](how-to.md).

```latex
\includegraphics[width=4cm,alt={Bar chart: sales doubled from 2024 to 2026}]{chart.pdf}
\includeimage[width=3cm,alt={Team photo, five people}]{team.heic}
\includevideo[width=6cm][alt={Play video: sorting demo, 40 s},caption={The list is sorted in three passes.}]{sort.mp4}
\AccFigure{Bars growing from zero}{\animategraphics[autoplay]{10}{bars-}{1}{20}}
```

- **The WCAG checker** (the accessibility button beside Search, Analytics and Settings) checks the open
  PDF, any PDF, and its source against WCAG 2.2 and PDF/UA: what fails, what to check by hand, what
  passes, with the page or line of each issue. For Beamer slides it checks the tagged copy too, and runs
  veraPDF when installed.
- **Tools > Check accessibility** lists what is missing (alt text, captions or transcripts, pause for
  looping media, link text, slide titles, table headers, colour contrast, link colour, language,
  title), with the line and WCAG 2.2 criterion. `TeXora --check-accessibility talk.tex [--strict]`
  prints the same for any editor or CI.
- **Build tagged copy** makes `talk.acc.pdf`, a tagged copy (LuaLaTeX, PDF/UA metadata, the
  document's language), through a wrapper file, so `talk.tex` and `talk.pdf` are not changed; then it
  checks the copy's tags and alt text. It is tagged, not validated: validate it with veraPDF
  (PDF/UA-2). `TeXora --build-accessible talk.tex [--handout] [--still]` does the same.

<details>
<summary>Keys, your own macros, Beamer and engines</summary>
<br>

| Command | Accessibility keys |
|---|---|
| `\includegraphics`, `\includeimage` | `alt={...}`, or `artifact` / `decorative` for decoration |
| `\includevideo` (second options) | `alt={...}` (what the link does), and `caption={...}`, `transcript={...}` or `transcriptfile=<file>` |
| anything else | `\AccFigure{description}{...}`, `\AccArtifact{...}` |

Transcripts given with `transcript=` are printed where `\AccTranscripts` is (for example in a last frame
with `[allowframebreaks]`), each linked from its video. Your own macros are checked too: add them to an
`accessgate-registry.toml` beside the `.tex` file, for example

```toml
[command.photo]
requires = ["alt = alt | artifact"]
```

**Beamer** refuses LaTeX's tagging, so for Beamer slides **Build tagged copy** makes its copy with the
`ltx-talk` class (TeX Live 2026). Frames, overlays, frame titles (as headings), pictures with their alt
text, columns, blocks, theorems, verbatim frames and the contents stay; themes and speaker notes are left
out; `<name>.acc-losses.txt` lists what the copy changed. A custom class or theme beside the
presentation goes along as `<name>.acc.cls` / `<name>.acc.sty`. Works with `ltx-talk` 0.4.6 and 0.6.12
(which needs LaTeX 2026-06-01: update LaTeX with it). Without `ltx-talk`, no copy is made and the check
still applies.

LuaLaTeX gives the best tags, pdfLaTeX tags too, and XeLaTeX's tags are incomplete. Validate PDF/UA-2
files with [veraPDF](https://verapdf.org) (`verapdf --flavour ua2 talk.acc.pdf`); the tagged copies of
the accessible templates pass. [PAC](https://pac.pdf-accessibility.org) does not state PDF/UA-2 support.

</details>

## AI assistant

<img src="screenshots/icons/assistant.png" width="22" alt="AI assistant"> (**A**, or **View > AI assistant**)
opens a sidebar on the right that knows the open presentation: the text of every slide, the notes, and
where you are (the slide on show, its overlay step, the view, the timer).

- **Offline coach** checks timing against the talk's duration, slides without notes and crowded slides.
  It needs no account and no internet. Click a tip to go to its slide.
- **Quick buttons**: **Explain slide**, **Draft notes**, **Simplify**, **Likely questions**, **Weak spots**
  and **Abstract**. In a `.tex` presentation that failed to compile, **Fix LaTeX error** asks for the fix.
- **Ask about your talk…** takes any question. The line under the sidebar's title says which slide the
  assistant sees, so *"shorten the notes here"* needs no slide number.

**Changes you approve.** The assistant never changes a file by itself. Notes it writes come as a
**Proposed notes** card holding only the notes, apart from the rest of the answer: **Replace notes**,
**Add below**, **Edit first** (opens the note editor) or **Dismiss**. They are saved like notes you write:
in a `.tex` presentation into the frame's `\note{}`, otherwise in the `.note.md` file. Slide changes
work the same way: a request such as *"put the second point first"*, or **Improve slide**, gives a card
showing the frame's lines removed and added; **Apply to slide** puts it into the `.tex` file and rebuilds
the slides (Cmd/Ctrl+Z in the LaTeX studio takes it back), **Edit first** opens it in the LaTeX studio to
adjust before saving, and **Dismiss** drops it. An answer without a card has
**Copy** and **Edit into notes for slide N…**.

**What the assistant may do**: propose notes (on at first), propose slide changes (on at first), keep
chats (on at first), and **See what is sent**.

In the question box, **Enter** sends and **Shift+Enter** starts a new line.

**Chats.** Each presentation keeps its own chats, saved after every answer in TeXora's data folder
(`assistant-chats`), never beside the presentation. Opening it again brings back the latest chat.
**Chats** at the top lists them by date, to open or delete; **+** starts a new one.

<details>
<summary>What a question sends</summary>
<br>

1. **Instructions**: what the assistant is for, and how to propose notes and slide changes.
2. **The talk**: its title, and the text and notes of every slide.
3. **What is on screen**: the view, the current slide's number, title, step, section, text and notes
   (and where they are kept), its LaTeX for a `.tex` presentation, the next slide, the audience screen
   and the timer.
4. **The conversation so far**, then your question.
5. With the Claude API only, when allowed: a picture of the current slide.

Nothing else from the computer is sent. **See what is sent**, under **What the assistant may do**, shows it exactly.

</details>

**AI brain** lists every AI TeXora can use, with **Test** to check it and **Use** to choose it. One is in
use at a time.

| AI brain   | Needs                                                   |
| ---------- | ------------------------------------------------------- |
| Claude Code | The `claude` program, signed in with a Claude account  |
| Codex CLI  | The `codex` program, signed in with ChatGPT or an OpenAI key |
| Gemini CLI | The `gemini` program, signed in with Google or a Gemini key |
| Ollama     | Ollama and one model (`ollama pull llama3.2`); runs offline on this computer |
| Claude API | An Anthropic API key (or `ANTHROPIC_API_KEY`)           |
| OpenAI API | An OpenAI API key (or `OPENAI_API_KEY`)                 |
| Gemini API | A Gemini API key (or `GEMINI_API_KEY`)                  |

Programs on this computer are found by themselves (**Check again** looks once more); **How to get it**
shows the download page and the install command. They run in an empty folder of TeXora's own. Codex runs
read-only, and Claude Code with its tools turned off and without the MCP servers, skills and plugins you
may use for other work, so they can only answer, and only about your talk. The Claude API can also be sent a picture of the current slide, to
read equations and figures (**Include a picture of the current slide**).

Slide text and notes leave this computer only when you ask something, and only to the AI in use; with
Ollama they stay here. Keys are kept in TeXora's settings file, which only your user account can read.
`TeXora --ai-test` checks the connection from a terminal.

## Keyboard shortcuts

On macOS, **Cmd** is used; on Windows and Linux, **Ctrl**. All shortcuts can be changed in Settings.
In the LaTeX studio, single-key shortcuts are inactive while editing.

<details>
<summary>All default shortcuts</summary>
<br>

| Action                      | Keys                | Action                       | Keys                     |
| --------------------------- | ------------------- | ---------------------------- | ------------------------ |
| Next / previous step        | Right, Space / Left | Next / previous slide        | Shift+Right / Shift+Left |
| First / last slide          | Home / End          | Go to slide                  | G                        |
| Reading guide on the notes  | Down / Up           | Back                         | Backspace                |
| Teleprompter: play or pause | K                   | Teleprompter: faster / slower | ] / [                   |
| Audience window             | F5                  | Fullscreen                   | F11                      |
| Black / white screen        | B / W               | Freeze audience              | F                        |
| Overview                    | O                   | Split view                   | S                        |
| Large slide                 | N                   | Cancel                       | Esc                      |
| Start or pause timer        | P                   | Stop and reset timer         | R                        |
| Set talk duration           | U                   | Bookmark slide               | M                        |
| Mark a question             | Q                   | Contents                     | T                        |
| Search                      | Cmd/Ctrl+F          | Analytics                    | Y                        |
| Pointer / pen / highlighter | V / D / H           | Eraser / laser               | X / L                    |
| Zoom to area                | Z                   | Zoom in / out / fit          | + / - / 0                |
| Undo ink / clear ink        | Cmd/Ctrl+Z / C      | Edit notes / save notes      | E / Cmd/Ctrl+Enter       |
| LaTeX studio                | Cmd/Ctrl+E          | Compile LaTeX                | Cmd/Ctrl+B               |
| Save source                 | Cmd/Ctrl+S          | Check required packages      | Cmd/Ctrl+K               |
| Toggle comment (studio)     | Cmd/Ctrl+/          | Comment / uncomment          | Cmd/Ctrl+] / Cmd/Ctrl+[  |
| Open file                   | Cmd/Ctrl+O          | Home                         | Cmd/Ctrl+L               |
| Close tab                   | Cmd/Ctrl+W          | Settings                     | Cmd/Ctrl+,               |
| AI assistant                | A                   |                              |                          |

</details>

## Command line

```sh
TeXora talk.pdf          # open a presentation (PDF or .tex)
TeXora --self-test       # check this copy; exit code 0 means it passed
TeXora --ai-test         # check the AI connection
TeXora --help            # all options
```

**? > Command-line tool** shows the path of the installed copy.

## Building from source

Requires [Rust](https://rustup.rs) (stable). The PDF engine (PDFium) is downloaded on the first build.

```sh
git clone https://github.com/khalidt/TeXora.git
cd TeXora
cargo build --release
./target/release/TeXora
cargo test
```

<details>
<summary>Project layout</summary>
<br>

| Path                 | Content                                                                                                                   |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| `src/`               | The application, in Rust with [egui](https://github.com/emilk/egui) and [PDFium](https://pdfium.googlesource.com/pdfium/) |
| `assets/`            | Icon, Home picture, fonts, sample lecture, templates and the LaTeX packages TeXora provides                              |
| `scripts/`           | Packaging, installer, release and icon scripts                                                                            |
| `installer/`         | Windows installer (Inno Setup)                                                                                            |
| `.github/workflows/` | Continuous tests and the release workflow                                                                                 |
| `screenshots/`       | Pictures used in this README                                                                                              |

</details>

## Licence

Copyright 2026 Khalid Alkhaldi. Licensed under [PolyForm Noncommercial 1.0.0](LICENSE): free to use,
modify and share for any non-commercial purpose, including personal use, study, teaching, research and
non-profit work. Commercial use requires the author's permission. The app icon and Home picture are the
author's artwork and are not covered by the licence. Libraries and fonts are listed in
[CREDITS.md](CREDITS.md) and [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).
