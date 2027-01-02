# Changelog

## 1.11.1

### Fixed

- **Arabic and Hebrew Text:** Right-to-left sentences in the LaTeX editor, and in the rest of TeXora, read from the right with their words in order instead of reversed.
  - English words and numbers inside them still read from left to right, and a sentence's full stop sits at its end.
  - LaTeX commands keep their order around right-to-left words, as in `\section{مقدمة البحث}`.
  - The cursor in the LaTeX editor follows the words; what is saved and copied is unchanged.

- **Chinese and Japanese Packages:** With the engine on **Auto**, documents that load `ctex`, `xeCJK`, `zxjatype`, `luatexja`, `jlreq` or a related class build with the engine they need instead of stopping with an error. (#33)
  - Packages loaded together, such as `\usepackage{amsmath,fontspec}`, count too.
  - So do packages in a shared preamble taken in with `\input`; only `.tex` files are read, to find package names.
  - Arabic and Persian documents that load `bidi`, `arabxetex` or `xepersian` build with XeLaTeX, and those that load `luabidi` with LuaLaTeX.
  - A package that is commented out no longer counts.
  - **Check packages** looks for the same engine as the build.
  - English documents, and Arabic with `babel` or `arabtex`, keep pdfLaTeX as before.
- **AI Error Messages:** When Claude Code, Codex CLI or Gemini CLI gives no answer, the test and the chat show the program's own reason, such as an expired sign-in, with how to sign in again. (#34)
  - Programs installed with npm find Node.js when TeXora is opened from the Dock.
  - An old Gemini CLI, or one that cannot sign in, explains that Gemini CLI now needs a Gemini API key or a company licence.

## 1.11.0

### Improved

- **Chinese, Japanese and Korean Text on macOS:** These letters are drawn with the system's own fonts, so a line keeps one font, one height and its bold weight. (#25)
  - Chinese and Japanese lines each keep the letter shapes of their own language, also when both are on screen; Simplified and Traditional Chinese are told apart in the same way.
  - The font follows the preferred language set in System Settings.
  - The cursor and selected text stay beside their letters in every language.
  - Latin and other text, and Windows and Linux, are unchanged.

### Fixed

- **Engine Comment Below an Introduction:** `% !TEX program` and `% !TEX root` are found on any line before `\documentclass`, not only in the first 12 lines. (#30)
  - A file that opens with a long comment block, such as the Tagged Article, Tagged Slides and Media Handout templates, now compiles with the LuaLaTeX it asks for instead of pdfLaTeX.
  - Comments within the first 12 lines are read as before, and a comment far below `\documentclass` is still ignored.

## 1.10.0

### Added

- **RPM Packages:** `.rpm` installers for Fedora, Red Hat Enterprise Linux, openSUSE and other RPM-based distributions, for x64 and arm64.
  - Install with `sudo dnf install ./TeXora-1.10.0-linux-x64.rpm` (or `zypper` on openSUSE).
  - Installs the same files as the `.deb`: TeXora in `/opt/texora`, `texora` on the PATH, a menu entry and an icon.
- **AppImage:** A portable download that runs on most Linux distributions without installing, for x64 and arm64.
  - Make it executable, then open it.
  - Where FUSE is missing, it runs with `--appimage-extract-and-run`.
- **Matching Updates:** The update notice offers the same kind of package that is installed: the `.deb` on Debian and Ubuntu, the `.rpm` on RPM-based systems, and the AppImage when running from an AppImage.

## 1.9.3

### Fixed

- **Crowded Tabs:** With many files open, tabs no longer run under the buttons at the right of the title row. (#27)
  - Tabs keep a readable width and scroll sideways; the mouse wheel scrolls them too.
  - The tab in front scrolls into view when it changes, or when a tab opens or closes.
  - When not all tabs fit, a list button beside **+** shows every open file.
- **Zooming Upright Pages:** A zoomed page grows into the free space beside or below it instead of staying in its original area. (#28)
  - Upright PDFs, such as papers and handouts, are no longer cut off on both sides while the space beside them stays empty.
  - Applies to the presenter views, the LaTeX Studio preview and the audience screen when it is set to Fit.
  - The column of an upright page widens as it is enlarged, unless its divider has been moved.
  - Pages at 100% look the same as before, and the pen, laser, links and clips follow the part that is shown.

## 1.9.2

### Added

- **Notes for Bookmarks and Questions:** Bookmarks and marked questions can now include notes of one or more lines.
- **Quick Note Editor:** After adding a bookmark or marking a question, a small note editor appears above the timer.
  - Press **Enter** or click **✓** to save.
  - Press **Shift+Enter** to insert a new line.
  - Press **Esc** or click **✕** to close.
  - Long notes scroll within the editor, which can be resized from its corner.
- **Keyboard Interaction:** Clicking the bookmark or question button focuses the editor for typing. Pressing **M** or **Q** leaves the keyboard on the slides, so presenting is not interrupted.
- **Notes in Contents:** Each note appears under its mark, shortened to its first sentence.
  - Click to expand or collapse it.
  - Double-click, or use the note button, to edit it.
- **AI Context:** The AI assistant includes the notes of the current slide's marks.
- Notes are saved with the presentation's other data in its `.texora.json` file.

### Improved

- **Messages:** Messages appear at the left, just above the timer, instead of covering it. In the teleprompter they appear above its controls.
  - Each message stays visible for at least 4 seconds.
  - A message that follows immediately (such as "Compiled" after saving a note) waits its turn instead of replacing the previous one.
  - Note confirmations are shorter, for example "Note for slide 1 saved in talk.tex".
- **Narrow Windows:** The timer and slide number row shrinks to fit when a sidebar is open in a small window. If space is still short, the duration label is hidden; **Present > Set Talk Duration** remains available.
- **AI Sidebar in Short Windows:** The chat area shrinks first, keeping the question box and privacy line visible.

### Fixed

- **Drawings Saved Promptly:** Ink is saved one second after the last change, so a crash or power loss no longer loses drawings made since the presentation was opened. (#24)
  - Covers drawing, highlighting, erasing, undo and clearing.
  - Never saves in the middle of a stroke, and saves at once when another tab comes forward.
- **Notes After a Frame:** A `\note` placed right after `\end{frame}`, including after the closing `}` of a surrounding group, is now recognized as that slide's note.
  - The note editor shows it when editing starts.
  - Saving updates it in place instead of adding a second `\note` inside the frame.
- **Symbols in Notes:** `\textbackslash`, `\textasciitilde` and `\textasciicircum` followed by a space are read as `\`, `~` and `^`, and saved back unchanged.
- **Slides in PDFs Without a `.nav` File:** Pages are now grouped into slides using their text as well as their page labels.
  - PDFs made with "show notes on second screen" could show too few slides (5 instead of 12), join different slides as steps, and save notes to the wrong slide.
- **Settings Saving:** Settings are saved in a single step, so a crash or full disk can no longer damage the file and reset all settings.

### Security

- **Movie Files in PDFs:** A `\movie` clip opens only if it is a video, audio or GIF file inside the presentation's folder or one of its subfolders. Previously, a PDF could point to any file, including a program or script, and open it when its slide was shown.
- **Opening Clips on Windows:** Clips are opened directly through Windows instead of `cmd`, so characters such as `&` in a file name can no longer run another command.
- Updated dependencies.

## 1.9.1

### Fixed

- **Long File Names:** File names in tabs and in Recent Files are shortened by their actual width. (#21)
  - Long Chinese, Japanese or wide Latin names no longer overlap the close button, the date or the edge of the list.
  - Long folder paths keep the part nearest the file.
- **Damaged or Unreadable Data:** A `.texora.json` or `.note.md` file that cannot be read is no longer treated as empty and overwritten. (#22)
  - A damaged file is kept under another name, such as `talk.texora.unreadable-1700000000.json`, before the first save.
  - A file that cannot be read is left untouched, and new changes are saved to a copy beside it. A message explains what happened.
  - These files are now replaced in a single step, so a crash or full disk never leaves a partial file.

## 1.9.0

### Added

- **AI Assistant:** A new sidebar, opened from the toolbar, the **A** shortcut or **View > AI Assistant**.
  - It knows the text and notes of every slide, plus the current slide, overlay step, view and elapsed time.
- **AI Actions:** One-click **Explain Slide**, **Draft Notes**, **Simplify**, **Likely Questions**, **Weak Spots**, **Abstract** and **Improve Slide**, plus **Fix LaTeX Error** after a failed compile. Any other question can be typed in the chat.
- **AI Providers:** Claude Code, Codex CLI, Gemini CLI, Ollama (local and offline), and the Claude, OpenAI and Gemini APIs.
  - Each provider has **Test** and **Use**, with setup guidance when it is not installed.
  - The Claude API can also receive an image of the current slide.
- **AI Change Review:** Proposed notes and slide changes appear as review cards and are never saved without approval.
  - Note cards: **Replace Notes**, **Add Below**, **Edit First** and **Dismiss**.
  - Slide cards show removed and added lines: **Apply to Slide** (updates the source and rebuilds), **Edit First** (opens the change in the LaTeX Studio) and **Dismiss**.
- **Persistent Chats:** Chat history is kept per presentation, and the latest chat returns when the presentation is reopened. **Chats** lists earlier conversations to open or delete; **+** starts a new one.
- **AI Permissions:** **What the Assistant May Do** turns proposed notes, proposed slide changes and chat history on or off. All are on by default.
- **Request Transparency:** **See What Is Sent** shows the exact request for the next question: instructions, slide text and notes, the current view and the conversation.
- **Offline Coach:** Presentation checks that need no account or internet: speaking time against the set duration, slides without notes, lengthy notes and crowded slides, each linked to its slide.
- **System Diagnostics:** **System Check** includes the AI connection. New command-line options: `--ai-test` checks the connection, and `--view assistant` opens with the sidebar.

### Improved

- **Notes Integration:** Notes from the assistant are saved like hand-written notes, in the frame's `\note{}` for `.tex` presentations or in the `.note.md` file otherwise, so they appear in the Presenter View.
- **Notes Editing:** Double-click the notes to edit them. Clicking outside the editor offers **Save**, **Don't Save** or **Keep Editing** when there are unsaved changes.
- **Question Input:** The input grows with its content and returns to one line after sending. **Enter** sends; **Shift+Enter** inserts a new line.
- **AI Sidebar Layout:** The chat has its own bordered panel, separate from the quick actions and the question input.
- **Teleprompter:** Separator lines between slides' notes, and circular background and text colour selectors.

### Security

- Updated dependencies.

## 1.8.3

### Fixed

- **PDF Notes Word Order:** A word set in a different font or size within a line of notes (bold, larger, or CJK next to Latin text) could be moved to the end of the line or dropped in the Teleprompter and Reading Guide. Lines are now assembled left to right.
- **Side-by-Side Notes Pages:** Hidden chart labels from a picture clipped to the slide half no longer appear in the notes.

## 1.8.2

### Added

- **Audience Screen Settings:** Available under **Settings > Audience Screen** and **Present > Audience Screen**.
  - **Detect Displays Automatically** (on by default) finds displays as they are connected or disconnected. **Look Every** sets the polling interval (1 to 30 seconds), and **Look for Displays Now** checks immediately.
  - **Fit**, **Fill** and **Stretch** set how a slide is shown when its aspect ratio differs from the screen's.
  - **High Resolution** (on by default) renders at the display's native resolution, up to 4K.

### Fixed

- **Display Hot-Plugging:** A projector or TV connected while TeXora is open is now detected and made the audience screen, and disconnection is handled.
- **Teleprompter Transitions:** The script passes quickly over the gap and heading between slides, so the reading band never waits on empty space. The gap between slides is smaller. **Band Follows Lines** (off by default) moves the band to the line being read.
- **Presenter Layout:** The current slide is never smaller than its automatic fit, including with a divider position saved at another window size.

## 1.8.1

### Fixed

- **Dual Displays on macOS:** With "Displays have separate Spaces" turned off, opening the audience window hid the Presenter View on the other display. The audience window now fills its display without a separate fullscreen Space, and **F11** toggles it between fullscreen and windowed.
- **macOS 27 Compatibility:** Opening the audience window could fail with "Unable to create Texture object". TeXora now renders with Metal on macOS; Windows and Linux are unchanged.

## 1.8.0

### Added

- **Reading Guide:** **Down** and **Up** highlight the next or previous line of the speaker notes. It works with written notes and with Beamer notes pages (skipping the header and slide thumbnail), keeps its position across overlay steps and resets on each new slide. In the Overview, the keys still move between slides. Both keys can be remapped in **Settings > Keyboard Shortcuts**.
- **Teleprompter:** A dedicated view, opened from the toolbar, **View > Teleprompter** or `--view teleprompter`. It shows the whole talk's notes as one continuously scrolling script, beside the current and next slide.
  - **Play/Pause** (**K**) and **Speed** (1 to 10, or **[** and **]**). The speed is remembered.
  - **Follow Slides** (on by default) advances the presentation as the script reaches each slide's notes, and changing slides moves the script to match.
  - **Dark** mode and custom background and text colours.
  - Scrolling with the mouse wheel or **Down** and **Up**; **Cmd/Ctrl** with the wheel sets the text size.
  - Notes are read from the source, the `.note.md` file or Beamer notes pages.

### Changed

- **Navigation Keys:** **Right**, **Left**, **Space**, **Page Up** and **Page Down** change slides, while **Down** and **Up** now control the Reading Guide. Saved shortcuts are migrated once, and custom assignments are kept.

### Fixed

- **Notes After Editing:** The notes area now returns to the rendered notes page once the slides rebuild, instead of continuing to show plain text.
- **Paragraphs in Notes:** `\par` in a `\note` now starts a new paragraph instead of appearing as text.

## 1.7.0

### Added

- **Accessibility Framework:** Three independent layers.
  - **Registry:** `accessgate-registry.toml` declares which commands carry structure and what they require. Custom macros go in a file of the same name beside the `.tex` file.
  - **Source Layer:** `accessgate.sty` (LaTeX kernel only) adds tags only when tagging is enabled and otherwise typesets as before, so documents never break.
  - **Checking:** Source and PDF checks, described below.
- **Alt Text and Transcripts:** `\includeimage` accepts `alt` and `artifact`. `\includevideo` accepts `alt`, `caption`, `transcript` and `transcriptfile`. `\AccFigure{description}{...}` describes any other content, such as `animate` animations. Placeholders are tagged as Figures or artifacts.
- **Accessibility Check:** **Tools > Check Accessibility** adds an Accessibility tab to the LaTeX Studio. It reports missing alt text, captions and transcripts, autoplaying loops, vague link text, untitled slides, unmarked table headers, and the document's language and title, each with its line and WCAG 2.2 criterion. `TeXora --check-accessibility talk.tex [--strict]` prints the same report for editors and CI.
- **Actionable Findings:** Each finding has a `file:line:column` location, the affected text, the problem and a fix. In the Accessibility tab, a finding opens its line with the text selected. Document-wide findings point to the relevant line, and colour findings suggest a passing colour.
- **Tagged Copy:** **Build Tagged Copy** produces `talk.acc.pdf` through a wrapper file, leaving `talk.tex` and `talk.pdf` untouched. It uses LuaLaTeX, the right `\DocumentMetadata` for the installed LaTeX and the document's language, then checks the structure, language and alt text. Also available as `TeXora --build-accessible talk.tex`.
  - **One Page per Slide** (`--handout`) puts each frame on a single page, so screen readers do not repeat text on every overlay step.
  - **Still Pictures** (`--still`) replaces animations with still images.
  - Beamer copies come with `<name>.acc-losses.txt`, listing what the conversion omitted or changed.
- **Tagged Beamer Slides (TeX Live 2026):** Beamer does not support LaTeX tagging, so the accessible build converts presentations to `ltx-talk`. Frames, overlays, titles (tagged as headings), images with alt text, columns, blocks, theorems, verbatim frames and the table of contents are kept; themes, transitions and speaker notes are omitted. A custom class or theme beside the presentation is converted with it. Without `ltx-talk`, no copy is made and the source check still applies.
- **`ltx-talk` Support:** Versions 0.4.6 and 0.6.12 (0.6.12 requires LaTeX 2026-06-01). With 0.6.12, its own table of contents and `\appendix` are used, frame labels are kept and `\againframe` is supported. A version mismatch with LaTeX is reported with update instructions.
- **WCAG Checker:** A sidebar that checks any PDF against WCAG 2.2 and PDF/UA. It covers tags, language, title, PDF/UA declaration, alt text, headings, table headers, links, annotations, fonts and bookmarks, and uses the LaTeX source when available. Each criterion shows pass, fail, manual check or not applicable, with fixes and **Go to Page** or **Go to Line**. It can build and check the tagged copy, and runs veraPDF when installed.
- **Reduced Motion:** `\AccMotion{animation}{still}`, the `still` option and `\AccStill`.
- **Colour Checks:** `[contrast]` (WCAG 1.4.3) for colour pairs set in the source, and `[linkcolour]` (WCAG 1.4.1) for links distinguished by colour alone.
- **Table Headers:** `\AccHeaderRows{n}` tags the first *n* rows of the following tables as headers.
- **Templates:** Six new templates.
  - Accessible slides: **Accessible Lecture**, **Accessible Media**, **Accessible Motion** and **Tagged Slides** (`ltx-talk`).
  - Documents: **Tagged Article** and **Media Handout**.
  - All pass the accessibility check.
- **Documentation:** [how-to.md](https://github.com/khalidt/TeXora/blob/main/how-to.md) covers recipes, validation, automation and a checklist. [Accessible.md](https://github.com/khalidt/TeXora/blob/main/Accessible.md) explains supported content and how tagging works.
- **PDF/UA-2 Validation:** Tagged Beamer copies and the accessible templates validate as PDF/UA-2 with veraPDF.

### Fixed

- **hyperref Option Clash:** `texoravideo` now loads hyperref only if nothing else has loaded it by the end of the preamble.
- **Video Options:** Options are parsed with brace awareness, so transcripts containing commas or brackets no longer affect `posterat`.
- **Problems Panel:** Error messages split across two log lines are shown in full.

### Changed

- **Video Guide Template:** Every clip has alt text and a caption, the document language is set, and a slide covers screen readers.

## 1.6.1

### Added

- **Modern Image Formats:** AVIF, WebP, JPEG XL, GIF, TIFF, BMP and HEIC/HEIF through `\usepackage{texoraimage}` and `\includeimage`, which takes the same options as `\includegraphics`. Before compiling, these images are converted to JPEG (or PNG, to keep transparency) in a `texora-images` folder and converted again only when changed. PNG, JPEG, PDF and EPS are passed straight to `\includegraphics`.
- **Built-in Decoders:** WebP, GIF, TIFF and BMP (`image`), JPEG XL (`jxl-oxide`) and AVIF (`avif-decode` with `rav1d`), all in Rust with no external installation.
- **HEIC/HEIF:** Decoded by an existing system tool (`heif-dec`, macOS `sips`, ImageMagick or the configured ffmpeg), because HEVC is patent-encumbered. These tools also serve as a fallback for unusual files. The release check blocks HEVC decoders from packages.
- **External Editor Compatibility:** `texoraimage.sty` is placed beside the presentation, so documents compile in any LaTeX editor with pdfLaTeX, XeLaTeX or LuaLaTeX. Without the `texora-images` folder, a labelled placeholder is shown instead of an error.

### Fixed

- **Videos in External Editors:** `texoravideo.sty` is now placed beside the presentation and kept up to date, without overwriting an unrelated file of the same name. With the `texora-video` folder, videos show their poster; otherwise a labelled placeholder is drawn.
- **Image Diagnostics:** Missing files, mismatched formats, unsupported formats and paths outside the presentation folder are listed as warnings with line numbers, and the build continues.

## 1.5.3

### Fixed

- **Custom Beamer Classes:** Frames written as `\frame{…}` or with custom frame environments (defined in the document, class or theme) now get notes, titles, folding and slide-to-source links.
- **`\againframe` Support:** A repeated slide shows the notes of its original frame, and notes written on it are saved to that frame.
- **Unmatched Frames:** When frames cannot be matched to slides one-to-one, source notes are not used and edited notes go to the `.note.md` file, with an explanation in the notes panel.
- **Status Row:** "Notes found" now also counts `\note{}` in the source.

### Changed

- **README:** An animated product tour, a media playback demo, and documentation for custom classes and themes.

## 1.5.2

### Added

- **Code Folding:** The LaTeX Studio folds environments, sections, the preamble and multi-line `{…}` groups, showing the number of hidden lines. Folded blocks open when the cursor or a jump enters them. Folding does not change the file.
- **Block Guide:** A gutter bar and highlighted first and last lines mark the block containing the cursor.

### Changed

- **Version Display:** The version is shown in the top row (opens About) and in the window title.
- **Errors and Warnings:** Counted separately in the Problems tab and listed errors first, each with a label. Line numbers are coloured by severity (errors red, warnings orange).

## 1.5.1

### Added

- **Video Audio:** Videos play with sound through ffplay (included with ffmpeg), kept in sync through play, pause, loop and slide changes. TeXora still contains no decoder of its own.
- **Audio Settings:** **Settings > Video > Play Sound** (on by default), and the `mute` option of `\includevideo` silences a single clip.
- **VLC Audio:** Without ffmpeg, clips opened in VLC play their sound there. The `mute` option and **Play Sound** also apply to VLC.

### Fixed

- **LaTeX Studio Focus:** The editor keeps keyboard focus after clicking Save, Compile, a checkbox or the slide, so typing no longer triggers presenter shortcuts.
- **Rebuild Behaviour:** The **Live** option was removed, and typing no longer saves or rebuilds. Rebuilds run on **Compile** (Cmd/Ctrl+B) or **Save** (Cmd/Ctrl+S) with **Rebuild on Save**.
- **Relative Paths:** Files opened from a terminal with a relative path now compile and check their packages.
- **Audio/Video Sync:** The picture follows ffplay's audio clock, keeping the two within about 5 ms, including after pause and resume.
- **ffplay Hardening:** ffplay runs with the same restrictions as ffmpeg: no window, no shell, local files and video formats only.
- **Video Guide Template:** The sample video includes audio.

## 1.5.0

### Security

- **ffmpeg Input Restrictions:** Clips are opened with `-nostdin -protocol_whitelist file` and an allow-list of video formats, so playlists and concat lists cannot make ffmpeg read other files or URLs.
- **VLC Argument Handling:** The clip path is passed after `--`, and only files identified as video by their content are opened.
- **Player Configuration:** The player program and its arguments come only from the user's Settings, never from a presentation or its folder.

### Added

- **Video and GIF Support:** `\usepackage{texoravideo}` and `\includevideo[width=…]{clip.mp4}`, with the options `autoplay`, `loop`, `posterat=<percent>` and `poster=<image>`. The LaTeX package ships with TeXora.
- **Playback:** GIFs play natively. MP4 uses a VLC or ffmpeg already installed: inline with ffmpeg, in its own window with VLC. TeXora contains no video decoder and never downloads one.
- **Video Settings:** **Settings > Video** selects the player (Auto, ffmpeg, VLC or Off), with a path and **Test** for each.
- **Missing Player Guidance:** **Get VLC**, **Get ffmpeg** and **Copy Install Command**. TeXora never runs the command itself.
- **Posters:** Generated with ffmpeg in a `texora-video` folder and regenerated only when the clip changes, so any PDF viewer shows them. Each video has one poster, and unused posters are removed. Clicking a video plays or pauses it.
- **Video Diagnostics:** Missing files, non-video files and paths outside the presentation folder are reported on the poster and under Problems.
- **Video Paths:** Videos can be in the presentation's folder or any subfolder, for example `\includevideo{videos/clip.mp4}`.
- **Video Guide Template:** A slide-by-slide guide to `\includevideo`, with sample media.

### Fixed

- **Local Packages:** Check Packages finds local packages, classes, themes and TikZ libraries beside the `.tex` file or in a named subfolder, and no longer reports them as missing (#3).
- **Animation Controls:** The control bar under an animation receives clicks again.

## 1.4.1

### Added

- **Wrap Text:** The LaTeX Studio wraps long lines at the editor width while line numbers still count source lines.

### Improved

- **Split Reset:** Double-clicking the divider between source and preview restores an even split.
- **Responsive Preview:** On a wide panel, the notes move beside the slide so the slide can use the full height.
- **Notes Page Sizing:** The studio's notes page box matches the page's aspect ratio.
- **Presenter Resizing:** Widening the slide column enlarges the current slide. In the large slide view, the notes page and next slide share their column at equal width.

### Fixed

- **Preview Width:** The LaTeX Studio preview keeps its dragged width.
- **Notes Page Edge:** The black line at the right edge of the notes page was replaced by a faint frame.
- **Presenter Layout:** The empty strip beside the notes page was removed.
- **Wide Headers:** Headers wider than the preview no longer push the slide past the window edge.

## 1.4.0

### Added

- **Catch-Up Prompt:** When behind schedule, a button offers to skip slides.
- **New LaTeX Presentation:** Available on Home and in the File menu, with eight templates.
- **Animated Templates:** Motion Lab, Flipbook and Media Studio.
- **Sample Lecture:** Opens with a 20-minute duration, a bookmark and example notes.

### Improved

- **Presenter Redesign:** Slide, notes and next slide on cards.
- **Top Row:** Open files, readiness status, the time of day and a **Present** button.
- **Drawing Tools:** Placed beside the slide in the large slide view.
- **Controls Row:** The timer, navigation, slide number and overlay step below the main panel.
- **Section Timeline:** Sections shown as a coloured bar with the current position and bookmarks.
- **Instant Notes:** Notes saved with Edit Notes show without waiting for a rebuild.
- **Notes Storage:** **Also save in the .tex file** chooses between `\note{...}` in the source and the `.note.md` file.

## 1.3.0

### Added

- **Commenting:** **Cmd/Ctrl+/** toggles comments on the selected lines in the LaTeX Studio, **Cmd/Ctrl+]** comments and **Cmd/Ctrl+[** uncomments. All three keys can be remapped in Settings.
- **`animate` Package Support:** Animations play as in Adobe Acrobat, with autoplay, looping, back-and-forth playback and their own frame rate. Click to play or pause; the presenter view has frame controls.
- **Video Clips:** `\movie` and media9 clips show a play button and open in the system video player. Autoplay clips start during the talk.

## 1.2.0

### Added

- **LaTeX Studio:** Edit the `.tex` source beside a live preview of the slide and its notes. Open it with the studio button, **View > LaTeX Studio** or **Cmd/Ctrl+E**, and save with **Cmd/Ctrl+S**.
  - Slides rebuild shortly after typing stops, or on save.
  - Problems with line numbers, required packages and the full log in one panel.
  - Double-click a slide to jump to its source; the preview follows the cursor.
  - **Check Packages** opens the package list.

### Fixed

- **Notes Consistency:** Notes match between the presenter and the LaTeX Studio.
- **Source Notes:** In `.tex` presentations, notes edited in the presenter are saved to the slide's `\note{...}`.
- **Studio Notes:** A `\note` edited in the studio shows in the presenter even when a `.note.md` file exists.
- **Rebuild Position:** The presenter stays on the current slide after a rebuild.
- **Tabs:** A note being edited stays with its presentation when switching tabs.

## 1.1.0

### Added

- **Notes Editing:** Edit any slide's notes with **E** or the edit button. Save with the tick or **Cmd/Ctrl+Enter**; cancel with the cross or **Esc**. **Write Notes** appears on slides without notes.
- **Notes File:** Saved beside the presentation as `<name>.note.md`.
- **Multilingual Notes:** Arabic, Chinese, Japanese, Korean and other scripts, with correct right-to-left layout and input for Arabic.
- **Colour Emoji.**

### Fixed

- **Font Coverage:** Arabic, CJK and emoji no longer render as empty boxes.
- **Encodings:** Notes files saved as UTF-16 or in legacy encodings open correctly.

## 1.0.1

### Added

- **Update Notifications:** TeXora checks for updates at launch and every few hours, with **See What's New**, **Later** and **Skip This Version**, and the right download for the platform.

### Changed

- **New LaTeX Presentation:** Disabled on Home.

### Fixed

- **Recent Files:** The remove button removes an entry immediately without flickering.

## 1.0.0

- First public release.
- Presenter and audience views, LaTeX Beamer compilation and speaker notes.
- Drawing tools, laser pointer, zoom, bookmarks, contents, search and analytics.
- Installers for macOS, Windows and Linux.
