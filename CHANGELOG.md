# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.17.2] - 2026-12-30

### Changed
- Cloud AI model lists updated: Claude Sonnet 5.6 and Opus 5.6, GPT-6.2 Sol,
  GPT-6.3 Astra, Gemini Helium and Mistral Large 4 added. Older Claude, GPT
  and Gemini models left the lists, on OpenRouter too, along with Llama 4
  Maverick; if you had one selected, your choice stays and you can switch
  models on the AI page.
- Soniox speech models moved to V6, because Soniox is removing V5 on
  2027-02-01. If you were using V5, you are switched to V6 automatically,
  in your settings and your Power modes.

## [0.17.1] - 2026-11-16

### Fixed
- Mac: Parlato no longer quits unexpectedly a few seconds after a dictation.
  Since 0.16.0 the pill was destroyed at the end of each dictation after it
  had become a floating panel, and that teardown could crash the app. The
  pill is now hidden and reused; the "Review before pasting" editor goes back
  to a normal window before it closes.
- Mac: if a system error like this happens again, its name is written to the
  log so it can be traced.

### Changed
- Windows: the pill is also hidden and reused between dictations instead of
  being rebuilt each time, so it shows up faster. It still never takes the
  keyboard from the app you are typing in.

## [0.17.0] - 2026-11-16

### Added
- **Gemma 4 E4B**, a new model for AI cleanup that runs on your computer
  (Google, about 5.2 GB). It wants 16 GB of memory for long texts; on 8 GB only
  short ones fit.
- **Parakeet Unified in 25 languages** (NVIDIA, about 2.5 GB), a speech model
  for 25 European languages with punctuation. You pick the language or let it
  detect it. It sits with the other NVIDIA models under "Show all versions".

### Changed
- Cloud AI model lists updated: Gemini 4 Hydrogen, GPT-6.1 Terra and Claude
  Fable 5.2 added (Fable 5.2 replaces Fable 5.1); Mistral Medium removed because
  Mistral is retiring it. New defaults: Gemini 4 Hydrogen for Google Gemini and
  Claude Haiku 5.5 for Anthropic (only for new setups; a model you already
  picked stays). If you had Mistral Medium selected it keeps working
  until Mistral shuts it off, and you can switch models on the AI page.
- Speech and local AI now run on voice-engine v0.4.0, the shared engine.

## [0.16.0] - 2026-11-13

### Added
- **Spoken commands** (Settings, on by default): say "new line", "new paragraph"
  or "scratch that" (removes the last sentence you said) while you dictate. In
  Spanish: "nueva línea", "nuevo párrafo", "borra eso". In French: "nouvelle
  ligne", "nouveau paragraphe", "efface ça". English phrases always work, plus
  the ones in your dictation language. They are applied before AI cleanup.
- **Spoken punctuation** (Settings, off by default): say "comma", "period",
  "question mark", "open quote" and so on to type the symbol, in English,
  Spanish and French (your dictation language).
- **Snippets** on the Dictionary page: say a trigger phrase, get a saved text,
  several lines if you like. Said alone, only the saved text is inserted (AI
  cleanup is skipped); said inside a sentence, just those words are replaced and
  AI cleanup never rewrites the snippet. Import and export as a CSV file
  (trigger, text).
- **Review before pasting** (Settings, off by default): the finished text opens
  in a small editor. Enter pastes it into the app you were in, Shift+Enter adds
  a line, Esc keeps it in History only. A text you changed is kept in History as
  your edited version. You can't start a new dictation while the editor is open.
- **Double-tap to keep recording** (Settings, on by default): with Hold to
  talk, press the dictation key twice quickly to keep recording without holding
  it, then press it once more to stop.
- More choices for the dictation shortcut: two modifier keys alone (for example
  Ctrl+Win or Ctrl+Alt), Caps Lock, the Menu key and Left Win on Windows, Esc
  (if you first set a different Cancel recording shortcut), and telling the left
  and right modifier keys apart. The Fn / Globe key is available on the Mac,
  with a note that macOS may also use it for emoji or dictation.
- When a shortcut is already used by the system (for example Win+L, Alt+Tab,
  Command+Space), Parlato now says so and asks you to pick another, instead of
  quietly not working.
- **Pair a power mode with a website** (Mac): the mode switches on when your
  browser is on that site. The first time, macOS asks to let Parlato read the
  address from the browser; Parlato only looks at the site name. Works with
  Safari, Chrome, Arc, Brave, Edge, Vivaldi, Opera and Chromium, and also
  Firefox and Zen, which Parlato reads through the Accessibility permission it
  already has (no extra prompt). Nothing switches while you type in the address
  bar.
- **AI cleanup can read the window you're typing in** (Mac): when that option is
  on, Parlato reads the text on screen on this Mac and throws the picture away.
  It needs the Screen Recording permission, shown on the Permissions page.
- A chart of **words per day or per week** on Home.
- **Edit a dictation in History**: change its text and keep your original (an
  "Edited" label and Restore original). After you save, Parlato suggests the
  words you changed ("Add to Dictionary?"); nothing is added until you click.
- **Import and export the Dictionary as a CSV file.**
- **Recent dictations** in the menu of Parlato's tray icon: the last three, click
  one to copy it.
- Right-click a power mode (or use its menu) to **Duplicate**, **Rename** or
  delete it.
- **OpenRouter as an online speech provider**, with Voxtral Mini Transcribe 3
  and GPT Transcribe. It uses your existing OpenRouter account key.
- **Recommended** tags in the setup wizard and on the Speech model page: the
  wizard asks which language you speak first and tags the matching model. IBM
  Granite is tagged Recommended for AI cleanup.
- Models downloading now show in the sidebar ("Downloading…", with a percentage),
  and a download still shows its progress if you leave the page and come back.
- When something goes wrong, the recorder pill now has a **Fix it** link that
  opens the right page (for example Permissions when the microphone is blocked,
  Microphone & shortcut when it stopped working, or Speech model).
- A warning when AI cleanup is on but not set up yet, and a link to get
  a key for online services.
- A short "AI cleanup didn't run. Pasted as spoken." notice after a dictation
  when AI cleanup was on but couldn't run.
- Parlato now asks before removing an account key, and says which model it will
  switch to.
- "Couldn't save that. Try again." when a setting can't be saved; the control
  goes back to its old value instead of looking saved.

### Changed
- The recorder pill now appears **above full-screen apps** on the Mac, without
  taking the keyboard from the app you're in.
- The sidebar and Home now say **Setup needed** or **Almost ready** (naming the
  one missing step) until dictation really works. "Ready" now means there is a
  speech model in use, a shortcut, a working microphone and, on the Mac,
  Accessibility allowed.
- Setup wizard: the language comes first, **Continue** needs a speech model in
  use (Skip is still there), the step count follows the steps you actually have,
  and it no longer ends with no model. A model that finishes downloading becomes
  the one in use if you had none.
- **One Delete button per model.** If other apps (Talaan, Ensayo) use the model,
  it asks whether to **Delete from Parlato** only or **Delete everywhere and free
  X GB**. This replaces Remove from this computer.
- Updates: the button now says **Update and restart**. If a dictation or file is
  still being transcribed, Parlato asks you to wait for it first.
- Hold to talk with double-tap on: a very quick tap now stops about a third of a
  second later, because Parlato waits to see if a second tap follows. Starting is
  never delayed. Turn Double-tap off for the old behavior.
- The model step and several other places use plainer words: "Speech model"
  instead of "How Parlato listens", "Writing style" instead of "prompt", "Silence
  detector" instead of the model's name, "Tap to start, tap to stop" / "Hold to
  talk" / "Hold or tap" for the shortcut modes, "Power mode" everywhere, and no
  more VoiceInk, OCR, hook, Silero, enhancement or token jargon. Delete buttons
  say what they delete (for example "Delete from Parlato only").
- The French text uses "vous" and the Spanish text uses "tú" throughout, and
  some screens that were still in English are now translated.
- Shortcut names (such as Left Command or Fn / Globe) are written the same
  way in the sidebar, the tray menu and Power modes.
- Error messages are translated and say what to do, instead of showing raw
  technical text.
- The dotted background is gone; the app uses a plain background in light and
  dark.
- The Microphone button on the Permissions page only shows when the microphone
  isn't allowed.

### Fixed
- The Keep audio recordings menu in Settings shows its choices (After 1 day,
  After 7 days...) instead of internal names. The Delete old dictations menu
  had the same problem and is fixed too.
- On the Mac, Paste last transcription works when its shortcut uses Control,
  Option or Shift: Parlato now waits for you to let go of the keys before
  pasting.
- A transcript is no longer lost if copying it to the clipboard fails: it stays
  in History with a note ("Couldn't copy to the clipboard. The text is saved in
  History."), and file transcriptions say the same.
- If an online model that transcribes while you speak takes longer than 20
  seconds, fails or returns nothing, Parlato now transcribes the saved recording
  instead. The recording of those dictations is kept in History too.
- If the microphone is unplugged or the disk fills up during a recording, Parlato
  stops, transcribes what it already heard and tells you, instead of carrying on
  with silence.
- When the microphone is blocked in your computer's privacy settings, the pill
  now says so, and Fix it opens the Permissions page.
- If Parlato quit or crashed during a dictation using a power mode, your own
  settings are restored the next time it starts, instead of staying changed.
- A slow Bluetooth microphone no longer freezes Parlato while it connects.
- A transcript already saved in History is no longer overwritten by a later
  failure. Old recordings are never cleaned up while one is being recorded.
- If History can't be opened, Parlato says so instead of silently not saving.
- Reading your account keys from the Keychain no longer holds up other keys.
- Logs no longer contain window titles, web addresses with paths, request
  details or your trigger words, and the log file now stays small while Parlato
  runs instead of only at startup.
- Exporting a CSV file now protects against spreadsheet formulas (text that
  starts with =, +, - or @ is stored as text).
- The Privacy dropdowns (for example Keep audio recordings) show their labels
  instead of internal names.
- Starting a new dictation right after another no longer shows leftovers from
  the previous one on the pill, and a late message from an old dictation can't
  appear on a newer one.
- On Windows, a window that closed no longer stays remembered as the place to
  paste.

### Removed
- Remove from this computer: it is now part of the single Delete button.
- The note that letting AI read the window you're typing in "is not available on
  Mac yet".

## [0.15.1] - 2026-11-03

### Fixed
- On a Mac with several screens of different sharpness (for example a Retina
  screen next to a regular monitor), the dictation pill now always appears on
  the screen with the mouse, instead of sometimes on the wrong screen or
  nowhere.
- On the Mac, Parlato asks for Keychain access at most once per launch when you
  use online AI cleanup or cloud transcription, instead of on every dictation.

## [0.15.0] - 2026-11-02

### Added
- **Remove from this computer** next to Delete on each downloaded model. Delete
  still only removes the model from Parlato; this one removes it for Parlato,
  Talaan and Ensayo and frees the space, after asking and naming the other apps
  that use it. If another app has the model open, nothing is removed and Parlato
  keeps working.
- New local AI models: Qwen 3.5 4B and Qwen 3.5 9B. IBM Granite 4.2 3B stays
  the default.
- One **Use graphics card** setting. It is on by default on the Mac, and on
  Windows when the PC has a dedicated graphics card. It covers Whisper on the
  Mac, Parakeet on Windows and local AI.

### Changed
- The dictation shortcut can now be any single key, not only a combination:
  choose **Custom key or combination…** and press one key. A key that types,
  such as a letter or Space, still types its character, so Parlato warns you
  and asks before using it. The other shortcuts (paste, copy, retry, history,
  cancel) still need a combination, because they block their key everywhere.
- Failed dictations in History now keep only a short, translated reason. The
  service's reply and the output of a command-line AI tool are no longer
  stored, and older failed entries are cleaned the first time Parlato starts.
- Error messages and logs no longer contain the web address of a request, so
  the words from your dictionary stay out of them when you use Deepgram.
- The recorder pill now floats a little higher above the taskbar and the Dock,
  so it no longer looks attached to them. On Windows it also follows the
  taskbar on any edge and the screen where your pointer is. On the Mac the
  pill now sits a steady 20 points above the Dock instead of drifting up.
- Your downloaded models now live in one folder that Parlato shares with
  Talaan and Ensayo, so a model downloaded by one app is not downloaded again
  by another. Parlato moves your existing models there by itself the first
  time it starts; nothing is downloaded again.
- Speech and local AI now run on the engine shared with Talaan and Ensayo.
- Whisper uses the Mac's graphics chip.
- Local AI runs in a separate helper program and stays ready between
  dictations.
- Updated the shared engine to version 0.3.3. Text from Whisper is joined
  with the engine's own rule for spaces between sentences. The "Graphics card
  failed, used processor" notice now appears only when the graphics card
  really failed, not when a model simply has no graphics card support.
- Turning "Use graphics card" off and on again tries the card again without
  restarting Parlato.
- A local AI answer that takes longer than a minute is still stopped and your
  raw text is pasted; the minute now starts once the model is loaded.
- Local AI models you import without a chat template now work instead of
  being refused.
- Voice detection now stays ready in memory instead of loading again for every
  dictation. It loads when Parlato starts (only if voice detection is on) and
  is released with the other models after the "Keep models ready" delay, or
  when you delete its model. Results are the same.
- On Windows, the installer now says "Parlato is open. Click OK to close it and
  continue installing." when Parlato is running during an update, instead of
  "Parlato is running! Click OK to kill it".

### Fixed
- Making the window narrow no longer adds scrollbars to the whole window or a
  blank area below the app; only the page scrolls.
- Punctuation and numpad keys now have readable names in the shortcut recorder
  (for example "/" instead of "VK_BF").
- The log no longer says the local AI model was loaded twice at every launch.

### Removed
- Qwen 2.5 3B, Llama 3.2 3B, Gemma 2 2B and Phi-3.5 mini are no longer offered
  for download. Files you already have keep working as imported models.
- The recorder pill no longer shows your words while you speak, and the
  "Show words as you speak" setting is gone. The pasted text never came from
  that preview, so dictation results are the same. Online models that
  transcribe while you speak still do, so their text is still ready the
  moment you stop; their notes now say that instead of promising words on
  screen.

## [0.14.1] - 2026-10-28

### Changed
- The recorder pill no longer has a shadow. Instead it has a thin green
  outline (orange when something failed), so it is easy to find on a dark
  desktop.
- The power mode picker on the recorder pill is redesigned: a dark list as
  wide as the pill, titled "mode", with a check on the current mode and its
  Alt+number key on the right. The pill itself stays the same when it opens,
  and the explanation line is gone.
- The notice shown when the graphics card fails for Parakeet is shorter
  ("Graphics card failed, used processor"), and a long label in any language
  is cut with an ellipsis instead of spilling out of the pill.
- The wording about your shortcut now follows how you set it up (hold, tap,
  or both): the Home how-to card and practice box, the onboarding "Try it"
  step, and the status card in the sidebar, which now just says
  "[key] to talk". The Home subtitle and the onboarding key step no longer
  assume you hold the key.
- The tray menu no longer shows the shortcut next to "Start or stop
  dictation", which makes it a little narrower.

### Fixed
- Copied images and formatting are kept more reliably after a dictation
  when another app is using the clipboard.

## [0.14.0] - 2026-10-22

### Added
- **Use the graphics card for Parakeet** (Windows, experimental): a switch
  on the Speech model page under NVIDIA models. It is off by default. If the
  graphics card does not work, Parlato falls back to the processor, says so
  once, and the dictation still pastes.

### Fixed
- Long dictations with Parakeet no longer drift into English or lose
  sentences: recordings over 15 seconds are now read in overlapping parts and
  joined back together.
- Pause other audio gives back the speakers it muted, even after you switch
  output (for example by plugging in headphones) or turn the setting off in
  the middle of a dictation. On a Mac it still follows the current output.

### Changed
- Deepgram is asked not to use your audio for training its models.

## [0.13.2] - 2026-10-19

### Fixed
- The recorder no longer squeezes "Cleaning up" onto two lines while it
  transcribes or cleans up; it is wider while the Cancel button shows.

## [0.13.1] - 2026-10-16

### Fixed
- Windows: Parlato no longer risks crashing with "illegal instruction"
  the first time a Whisper model runs. The Whisper engine could be built
  for the newer processor of the machine that made the release; it is now
  built for a fixed baseline that most PCs since about 2015 have (AVX2),
  and for any Windows on ARM PC.

## [0.13.0] - 2026-10-16

### Added
- **Auto-send** in Power modes: press Enter, Shift+Enter or Ctrl+Enter
  (Return, Shift+Return or Cmd+Return on a Mac) right after the text is
  pasted, for chats and AI assistants.
- A **Cancel** button on the recorder while it transcribes or cleans up:
  nothing is pasted, the text stays in History.
- AI cleanup: a **Try it** box to see what the chosen model and style do
  with a sentence, without dictating.
- **Keep models ready**: speech and cleanup models now stay loaded for
  5 minutes after a dictation, so the next one starts faster. Choose the
  time on the Speech model page.
- Settings: **Run setup again**, and on Mac **Hide the Dock icon**.
- Transcribe a file: drop or pick **several files**; they run one after
  another.

### Changed
- When a dictation fails, the recorder now **says why** instead of
  disappearing, and says "Nothing heard" when there was no speech. Copy,
  retry and paste-last shortcuts show their result there too.
- If Parlato cannot paste into an app, the text stays on the clipboard
  and in History, ready to paste by hand (Windows used to lose it).
- AI cleanup keys are checked with the provider when you save them, and
  a wrong key or unknown model no longer delays every dictation with
  retries. The built-in local cleanup gives up after 60 seconds.
- Faster online dictation: connections are reused between dictations.
- Live online transcription falls back to the recorded audio if the
  connection fails.
- Model downloads resume after a dropped connection, stop waiting on a
  stalled one, and are checked against a fixed version of each file.
- History: the All / AI cleaned / Failed filter covers every dictation,
  and Export says how many it saves and where. Home totals now count the
  whole history.
- Power modes: the language is picked from a list, and modes without an
  icon show their first letter. The AI cleanup page can be set up while
  cleanup is off.
- Language names, file sizes and the voice detection settings are shown
  in the app's language. Spanish uses the same informal tone everywhere.
- Deleting a Whisper model asks first, like the other models.

### Fixed
- A file transcribed in the background no longer mixes its result with a
  dictation made at the same time.
- The update banner and the Settings update button no longer download at
  the same time.
- Mac: the command-line AI engine used Windows commands; Power modes and
  the menu bar show Mac key names in French and Spanish.

## [0.12.0] - 2026-10-15

### Added
- Online speech models: AssemblyAI **Universal-3.6 Pro** (32 languages,
  with live words), ElevenLabs **Scribe v2 Medical**, and xAI **Grok Voice
  Transcribe 2.0**, which replaces the older Grok model. Your custom words
  now also reach ElevenLabs and xAI.
- Online speech: **Gemini 3.5 Transcribe**, Google's dedicated
  transcription model, replaces Gemini 2.5 Pro and Flash, which Google no
  longer offers to new accounts. It also uses your custom words.
- AI cleanup: **Claude Haiku 5.5**, and a box to type any model ID for
  OpenRouter.

### Changed
- AI cleanup lists drop models their providers have retired or are
  retiring: Claude Haiku 4.5, GPT-5.4 nano, GPT-4.1, Gemini 3.7 Flash
  and Gemini 3.5 Flash. If you picked one of them, it keeps working until
  the provider turns it off; choose a newer model when you can.
- ElevenLabs **Scribe v1** is retired by ElevenLabs; Scribe v2 takes its
  place.
- Settings that point to a renamed or retired online speech model move to
  its replacement automatically.

## [0.11.1] - 2026-10-15

### Fixed
- Windows: Whisper models transcribe much faster. The Windows build
  compiled the Whisper engine without speed optimizations.

## [0.11.0] - 2026-10-14

### Added
- Mac: **Pause other audio** (Settings) now works on the Mac. It mutes
  music and videos while you dictate and restores them afterwards, the
  same as on Windows.
- Mac: **Power modes** can be paired with an app. The **Add app** picker
  lists the apps in your Applications folders and the ones that are open,
  and the mode switches on by itself when you dictate in that app.
  Pairing with a website is still Windows only.

## [0.10.0] - 2026-10-05

### Added
- Speech model: a **Processor use** setting to choose how many processor
  threads the speech models on this computer (Whisper and Parakeet) use.
  **Automatic** is the tested default; a button puts it back after a
  change.
- Settings > About: a **Buy me a coffee** button to support Parlato.
- On GitHub: a [FAQ](docs/FAQ.md), a bug report form for
  [issues](https://github.com/mmnzns/Parlato/issues/new/choose) and a
  Sponsor button.

### Changed
- AI cleanup: the built-in writing styles (Default, Assistant) no longer
  show an edit button. Their text is restored at every start, so edits
  never stuck. Use the copy button to make your own version.
- French and Spanish: the app now spells words with their accents
  ("Paramètres", "dictée", "Añadir", "¿Borrar este dictado?") instead of
  plain letters, matching the tray menu. The language list shows
  Français and Español.
- French and Spanish: key names in shortcuts are translated, in the app
  and in the tray menu (for example "Ctrl+Maj+Espace", "Alt droit").
- French and Spanish: three settings that were still in English (the
  Parakeet execution engine, and the context size and maximum answer
  length of local AI cleanup) are now translated.

### Fixed
- Transcription no longer hangs for up to a minute when voice detection
  is on. Voice detection used every processor thread, which made it far
  slower than the work itself (33 s instead of 0.5 s for 49 s of audio on
  a 16-thread PC). It now uses two.
- Parakeet models are up to 1.7 times faster: they now use three quarters
  of the processor threads instead of a fixed four (0.86 s instead of
  1.53 s for 49 s of speech on a 16-thread PC).
- Whisper models are up to four times faster on computers with many
  processor threads. Whisper used every thread, which made it slower, not
  faster (11.6 s instead of 2.9 s for 6 s of speech on a 16-thread PC).
  It now uses three quarters of them.
- Power modes can no longer be wiped by a settings file Parlato fails to
  read. Parlato now keeps a backup copy and refuses changes instead of
  starting from an empty list, and the Power modes page still loads when
  one of its model lists fails.
- History: a dictation cut off by closing Parlato no longer stays on
  "Transcribing..." forever. At the next start it moves to **Failed**,
  with its recording, so **Transcribe again** can finish it.
- AI cleanup: copying a built-in writing style now makes a style you can
  edit and delete, with its description in your language. Copies made
  before are repaired at the next start.

## [0.9.1] - 2026-09-30

### Added
- Settings > **Delete all Parlato data**: removes downloaded models,
  history and recordings, settings, logs, start at login and saved
  account keys from this computer (and, on a Mac, Parlato's privacy
  permissions), then quits. Do this before removing the app so nothing
  is left behind. The [install guide](docs/INSTALL.md#removing-parlato)
  has the full removal steps for Windows and Mac.

### Changed
- Windows: answering **Yes** to "delete all Parlato user data" when
  uninstalling now also deletes the saved account keys from Windows
  Credential Manager.

## [0.9.0] - 2026-09-30

### Added
- **Parlato for Mac** (Apple silicon, macOS 13 or later): the shortcut
  (Right Option by default), pasting, a permissions step in setup,
  a menu bar icon, Mac key names and a `.dmg` installer. A few features
  are not on the Mac yet; see the install guide.
- Install guide for Windows and Mac: [docs/INSTALL.md](docs/INSTALL.md).
- Settings > Log file opens the folder with `parlato.log`, to attach to a
  bug report. It records timings and errors, never what you dictate.

### Changed
- Settings: when an update is found, "Check for updates" turns into
  "Update now", which downloads and installs it and restarts Parlato,
  like the update banner does.
- Wording no longer mentions Windows or "this PC" ("Same as computer",
  "Stored only on this computer"), so it reads right on both platforms.
- Dark mode now also covers drop-down menus, scrollbars and the window's
  title bar.
- The live text setting says it works with Parakeet Unified on your
  computer, not only with online models.

### Fixed
- Delete buttons (History, speech models, local AI models, prompts) ask
  "Are you sure?" again. In 0.8.0 they deleted right away.
- Power modes made before 0.8.0 get their Alt+number shortcuts back.
- The update banner shows the release date in a readable form
  ("Sep 30, 2026") instead of a raw timestamp.

## [0.8.0] - 2026-09-30

### Added
- Power modes: "Add app" lists the apps installed on this PC (open ones
  first) with a search box, so there is no program name to guess. Typing
  a program name is still possible for apps not in the list.
- The installed version ("Parlato v0.8.0") shows at the bottom of the
  sidebar.
- Live text while you talk now works with Parakeet Unified (English), not
  only with online services. It appears about a second after you start
  and follows along as you speak. The pasted text still comes from the
  usual full pass after you stop.

### Changed
- Power mode shortcuts are chosen per mode (Alt+1 to Alt+0, or none)
  instead of following the order of the list. New modes have no shortcut.
  Modes made before this change start without one and need it set again.
- New users start with "Add a space after the text", "Tidy up paragraphs"
  and "Remove filler words" turned on ("Put my clipboard back" already
  was). Anyone who has set these switches keeps their choice.

### Fixed
- Text boxes and dropdowns no longer show a double border when selected:
  their own border darkens instead of a second ring appearing around it.

## [0.7.1] - 2026-09-29

Ports from VoiceInk 2.21.

### Added
- Moondream Parakeet Ultra (Parakeet v3 retrained by Moondream, 25
  languages, about 670 MB) is now the "English, French, Spanish and more"
  pick. Parakeet v3 stays under all versions.
- AI cleanup: "Other model (type its ID)" for Anthropic, OpenAI, Gemini,
  Mistral, Groq and Cerebras, to use a model released after this version.
- Power modes: duplicate a mode. The copy keeps its settings but no paired
  apps or websites.
- Power modes recognise the Perplexity Comet browser.

### Changed
- Cerebras AI cleanup defaults to Qwen 3.8 27B.
- With voice detection on, Parakeet and Nemotron skip silence too, like
  Whisper already did.

## [0.7.0] - 2026-09-29

First release of **Parlato**, a fork of Parla 0.6.1 by Florian
(LitteRabbit-37), renamed with the author's permission. Parlato installs
as its own app: it does not share settings, API keys or updates with Parla,
and both can be installed side by side.

### Added
- New interface, "Workbench", on every screen: Home, History, Microphone &
  shortcut, Speech model, AI cleanup, Settings, Power modes, Dictionary,
  Transcribe a file, Onboarding, and the recorder pill.
- Speech model page organised by company. Local models are grouped by who
  makes them (NVIDIA, OpenAI), online ones by the service you sign up with.
  Each company shows a few plain choices ("Best for English", "Fastest",
  "Most accurate"...); every other version is one click away.
- NVIDIA Parakeet Unified EN 0.6B (April 2026), now the recommended English
  model. The int8 version is about 660 MB.
- NVIDIA Nemotron 3.5 ASR 0.6B (September 2026): 35 languages, including
  Chinese, Japanese, Korean, Hindi and Arabic.
- Whisper Small, Medium and Large v3 (Q5_0), and IBM Granite 4.2 3B for AI
  cleanup on this PC.
- History: play back a recording and transcribe it again with the current
  model.
- Transcribe real audio and video files.
- The shortcut key on Home and in the sidebar opens the shortcut settings.
- A one-time notification when the window is closed and Parlato keeps
  running in the tray.
- Model names and descriptions in English, French and Spanish.
- Settings > About credits Parla, VoiceInk and every model's licence
  (`THIRD_PARTY_NOTICES.md`).

### Changed
- Tray menu wording is plainer ("Start or stop dictation", "Same as
  Windows").
- Local AI cleanup uses each model's own chat template, which gives cleaner
  output.
- Online AI cleanup model lists refreshed; settings some models reject are
  no longer sent.
- Updates come from this repository and are signed with Parlato's own key.

### Removed
- Qwen 2.5 3B is no longer offered for download: its licence allows
  research and non-commercial use only. Existing downloads keep working.

### Fixed
- A cancelled model download showed as an error.
- Retrying the last dictation from the tray now works on its own copy of
  the recording.

## [0.6.1] - 2026-09-23

Bug-fix release: the clipboard crash reported in issue #13, plus the VoiceInk
2.13 catch-up items that were left out of 0.6.0 (Unicode word boundaries,
trigger-word priority, refreshed enhancement prompts, cloud model ids).

### Fixed
- Crash `STATUS_HEAP_CORRUPTION` (0xc0000374) after a dictation when an image was on the clipboard (issue #13). The clipboard backup enumerated every format and treated each handle as global memory; Windows synthesizes `CF_BITMAP` from `CF_DIB` whenever an image is copied, so an `HBITMAP` ended up in `GlobalSize`, which is undefined behaviour and kills the process on some machines. The backup and the restore now skip every non-`HGLOBAL` format: `CF_BITMAP`, `CF_PALETTE`, `CF_METAFILEPICT`, `CF_ENHMETAFILE`, `CF_OWNERDISPLAY`, the `CF_DSP*` variants, the private range (0x200-0x2FF) and the GDI object range (0x300-0x3FF). Images are still preserved through `CF_DIB` / `CF_DIBV5` / PNG and Windows re-synthesizes `CF_BITMAP` on restore. Present since 0.1.0.
- Word replacements no longer match inside words containing non-ASCII letters (VoiceInk commit 491f581): a rule `ERN -> EAN` used to turn "vergrößern" into "vergrößEAN" because the boundary class was `[a-zA-Z0-9]`. Word characters are now Unicode letters, marks and digits, with the non-spaced scripts (Han, Hiragana, Katakana, Hangul, Thai) exempted so a Latin term flush against CJK text still matches.
- The clipboard is restored even when the Ctrl+V simulation fails (VoiceInk `CursorPaster`, commit 8ce493d); previously a failed paste left the transcript in the clipboard and dropped the user's previous content.
- Trigger words are resolved like VoiceInk `ModeTriggerWordDetectionService`: candidates from all prompts are sorted by trigger length first, then prompt order, so "hey claude" on one prompt beats "hey" on another. Trigger words are also normalized on save (trimmed, empty entries dropped, case-insensitive duplicates removed).

### Changed
- Enhancement prompts rewritten to VoiceInk 2.13 (`Core/Enhancement/AIPrompts.swift`, `PromptTemplates.swift`, commits 5706e83 and eda5ccb): the system template is now the structured `<SYSTEM_INSTRUCTIONS>` block (task, rules, context rules, task instructions, worked examples, output requirements) with explicit self-correction handling, spoken number / currency / date normalization, paragraph and list rules and a prompt-injection guard. The predefined Default and Assistant prompts are refreshed automatically on launch (they are read-only in Parla, like VoiceInk's predefined prompts), user-created prompts are untouched. The optional Chat, Email and Rewrite templates use the VoiceInk 2.13 texts; Rewrite is a full instruction block like in VoiceInk.
- Cloud transcription model ids aligned on VoiceInk 2.13: AssemblyAI `universal-3-5-pro` (batch + realtime, `mode=balanced`, up to 1000 key terms) and `universal-2` (batch only, 200 key terms), following LLMkit 95b29c2 which no longer sends a prompt; Soniox `stt-async-v5` / `stt-rt-v5`; Cartesia `ink-2` (English only). Previously selected ids keep working: the old AssemblyAI ids are mapped to their successor, the Soniox v4 ids are passed through. Gemini transcription keeps the 2.5 models for now: VoiceInk's `gemini-3.5-transcribe` uses a different API (Files upload + `interactions`), which will come with Gemini streaming.
- ElevenLabs streaming sends `no_verbatim=true` (VoiceInk fix for #808, disfluencies removed like in batch) and the custom vocabulary as `keyterms` (trimmed, 20 characters max, 50 terms), matching LLMkit's `ElevenLabsStreamingClient`.


## [0.6.0] - 2026-09-16

Feature release catching up with VoiceInk 2.x on shortcuts and the recorder
pill: additional global shortcuts including "paste last transcription"
(issue #11), a tray menu that shows the configured shortcuts, live text in
the pill while you speak, and refreshed LLM model lists (issue #12).

### Added
- Additional global shortcuts (issue #11), mirroring VoiceInk 2.x `Features/Shortcuts` (`ShortcutAction.globalUtilityActions`, `RecordingShortcutManager.handleGlobalShortcut`, `LastTranscriptionService`): "Paste last transcription (original)", "Paste last transcription (enhanced)", "Retry last transcription", "Open history" and a customizable "Cancel recording" shortcut, all unset by default like VoiceInk. Plus a Parla-specific "Copy last transcription" shortcut: VoiceInk only exposes copying as a menu accelerator (Shift+Cmd+C, active while the menu is open), Parla makes it a real global shortcut. Shortcuts are captured with the existing combo recorder, validated like VoiceInk `ShortcutValidator` (no bare text key without a modifier except F-keys, Alt+digit reserved for Power Mode profile selection, no two actions on the same keys) and the matched key events are swallowed so the target app never receives them. Paste actions wait 150 ms before Ctrl+V like VoiceInk and target the window that had focus when the shortcut was pressed. Retry re-transcribes the last recording's audio with the current source (enhancement included), copies the result to the clipboard and adds a new history entry; it refuses while a recording is in progress. Stored under the existing `hotkey` settings key (`actions` sub-object, older configs load with everything unset).
- Custom cancel-recording shortcut (VoiceInk `RecorderPanelShortcutManager`): when set, it replaces the double-Escape while the recorder is visible; the reset button restores double-Escape. On the first Escape of a double-Escape cancel, the pill now shows "Press Esc again to cancel" once (VoiceInk `showEscapeConfirmationHintIfNeeded`, key `escape_cancel_hint_shown`, reset with the cancel shortcut).
- Tray menu rebuilt on the VoiceInk 2.x `MenuBarView` layout: "Open Parla", "Toggle recording" (shows the primary shortcut), a "Power Mode: <active>" submenu listing enabled profiles with a check mark plus "Manage Power Mode" / "Manage AI models", an "Audio input" submenu to pick the microphone (system default or a specific device, persisted and used by hotkey recordings), "Retry last transcription", "Copy last transcription" and "History" with their configured shortcuts displayed in the accelerator column, a "Launch at login" check item, then Settings / Check for updates / Quit. Before the onboarding is completed the menu only offers "Complete onboarding" and "Quit". Labels follow the UI language (en/fr/es). "Toggle recording" now runs the same full cycle as the hotkey (pill, Power Mode, screen context, mute) instead of the bare manual recorder, and a recording started from the tray is stopped by the next press of the recording shortcut.
- Live text in the recorder pill while you speak (VoiceInk `MiniRecorderView.hasLiveTranscript`, `LiveTranscriptView`, commit 42f7ec8): with a streaming cloud provider (ElevenLabs, Deepgram, Mistral, Soniox, Speechmatics, AssemblyAI, Cartesia, xAI) the pill widens from 184 to 300 px and shows the running transcript above the control bar, scrolling as text arrives. New "Live text display" toggle in Settings (`show_live_transcript`, on by default). Previously the text was only revealed after the recording stopped. Local Whisper / Parakeet stay batch-only (VoiceInk's local streaming relies on FluidAudio, which has no Windows equivalent yet).
- Persisted microphone selection (`selected_input_device`), shared by the Audio Input panel and the tray submenu, used whenever a recording starts without an explicit device (hotkey, tray). Falls back to the system default when the device is not connected.
- Recorder pill controls aligned on VoiceInk 2.x `RecorderComponents.swift`: the left button is now a record / stop button (grey when ready, red while recording, inactive during processing, `RecorderRecordButton`) running the same full cycle as the hotkey; the prompt selector that VoiceInk removed from its pill (commit d59dfde) is gone too, the prompt is carried by the Power Mode profile. The right button keeps the Power Mode popover, now opened on hover as well as on click and closed 250 ms after leaving both the button and the popover (`RecorderModeButton.syncPopoverVisibility`), with clickable rows that apply the profile (`ModePopover`).
- The pill popover is rendered in its own always-on-top, non-activating window ("recorder-popover", pre-created hidden with the pill), like VoiceInk's NSPopover. The pill window is no longer resized to make room for the popover, which removes the visual jumps seen when opening it.
- Cloud transcription timeout setting on the AI Models page (VoiceInk `CloudTranscriptionSettings`, commit 1bab779): 10 s to 30 min, default 30 s. The batch HTTP client used to be hard-coded to 120 s.

### Changed
- LLM enhancement model lists aligned on VoiceInk 2.13 `AIService.availableModels` (issue #12): OpenAI gpt-5.6-luna (default), gpt-5.6-terra, gpt-5.6-sol, gpt-5.5, gpt-5.4 family and gpt-4.1 family; Gemini gemini-3.7-flash (default), 3.6-flash, 3.5-flash-lite, 3.5-flash, 3.1-pro-preview, 3.1-flash-lite, 2.5-flash-lite; Anthropic claude-sonnet-5 (default) and claude-haiku-4-5; Mistral small (default), medium, large; Cerebras gpt-oss-120b, gemma-4-31b, zai-glm-4.7; Groq gpt-oss-120b / 20b. Reasoning parameters follow VoiceInk `ReasoningConfig.swift` (no reasoning for GPT-5.x, "low" thinking for Gemini 3.7 Flash and 3.1 Pro, "minimal" for the other Gemini 3.x, `reasoning_format: hidden` for Cerebras gpt-oss, `include_reasoning: false` for Groq gpt-oss). A previously selected model that is no longer listed stays selectable as "(current)" in the dropdown.
- Sound feedback volumes lowered to VoiceInk 2.x values (start / stop 0.3, cancel 0.2, commit 81157a5) instead of 0.4 / 0.4 / 0.3.
- The recorder pill no longer shows the final streaming text during the "Transcribing" step; like VoiceInk it shows the processing badge once the recording stops.


## [0.5.0] - 2026-07-19

Feature release: keyboard shortcuts to switch Power Mode profiles while
recording (issue #8), plus a fix so the Parakeet GPU build actually runs
inference on the GPU instead of silently falling back to CPU (issue #9).

### Added
- Power Mode profile selection shortcuts (issue #8), mirroring VoiceInk `MiniRecorderShortcutManager`. While the mini-recorder is visible, `Alt+1`..`Alt+9` and `Alt+0` select the 1st..10th enabled profile (in stored order) and apply it live. The low-level keyboard hook only arms these shortcuts while recording and only for as many profiles as actually exist, and it swallows the keystroke so the digit is never typed into the focused app. It captures `Alt` alone: `AltGr+digit` (AZERTY, where Ctrl is down) and any Ctrl/Shift/Win combo pass through, and a digit that already matches the user's configured record hotkey is not hijacked. Manual selection preserves the original pre-recording baseline, so the end-of-dictation restore still returns to the settings from before recording, not to the previously applied profile. `Alt+N` hint badges are shown next to each enabled profile in the Power Mode settings list and in the mini-recorder profile popover (en/fr/es).

### Fixed
- Parakeet GPU builds now actually run inference on the GPU (issue #9). The engine loaded Parakeet with `from_pretrained(dir, None)`, which parakeet-rs resolves to `ExecutionProvider::Cpu` (the enum default), so building with `cuda-onnx` or `directml-onnx` only exposed the provider variant and flipped the cosmetic UI label while inference kept running on CPU. The execution provider is now passed explicitly, gated by feature (Cuda for `cuda-onnx`, DirectML for `directml-onnx`, CPU otherwise), and each GPU provider falls back to CPU automatically if initialization fails.

## [0.4.1] - 2026-07-14

UX release: the AI Models screen is reworked to match VoiceInk so
choosing a cloud provider is no longer confusing (issue #6).

### Changed
- AI Models page redesigned to match VoiceInk `ModelManagementView`, fixing the confusing cloud-provider flow (issue #6). The three source tiles (Local / Parakeet / Cloud) are replaced by a "Default Model" header showing the active model, a Recommended / Local / Cloud pill filter (purely visual), and a unified list of model cards. Each card exposes a three-state action button mirroring VoiceInk `CloudModelCardView`: "Configure" (cloud API key entered inline) becomes "Set as Default" once the key is verified, then "Default Model" once active. Verifying a cloud key now only stores the key; the provider is applied only when the user explicitly clicks "Set as Default", so nothing silently falls back to Local and the active model stays named in the header and highlighted in the list. Whisper and Parakeet models share the Local filter and the `.bin` import moves to a card at the end of that list. No backend change: Whisper activation composes the existing `set_selected_whisper_model` + `set_transcription_kind` commands. The old `CloudProvidersPanel`, `ModelsPanel`, `ParakeetPanel` and `TranscriptionSourcePanel` are removed.

## [0.4.0] - 2026-06-27

Feature release: optional audio cues so the recording state is audible
without watching the screen (issue #5).

### Added
- Sound feedback cues on recording start, paste and cancel (issue #5), mirroring VoiceInk `SoundManager.swift`. Three short cues reused from VoiceInk (`recstart` / `recstop` / `esc`) are embedded in the binary and played via `rodio` on the cpal output device at reduced volume (0.4 / 0.4 / 0.3). A new "Sound feedback" toggle in the Recording settings card (`sound_feedback_enabled`, on by default) gates them, persisted like the other recording settings and translated in en/fr/es. The start cue plays before microphone capture begins so it never leaks into the recording; the stop cue fires at the paste site in the pipeline (like VoiceInk it doubles as a "text inserted" confirmation, and is therefore skipped for empty transcriptions); the esc cue plays on cancel. To keep the start cue audible when "Mute system audio during recording" is enabled, the system mute now engages 300 ms after start (deferred and cancellable, so a tap-then-stop shorter than that never mutes).

## [0.3.2] - 2026-06-08

Bug-fix release: Dashboard error on "Last 7 days" / "Last 30 days" filters
(issue #4) and autostart now leaves Parla in the tray instead of opening
the main window.

### Fixed
- Dashboard "Model performance" now works for the "Last 7 days" and "Last 30 days" filters. The frontend was sending `last_7_days` / `last_30_days` while the Rust `MetricsPeriod` enum, serialized with `rename_all = "snake_case"`, expects `last7_days` / `last30_days` (heck's snake_case does not insert an underscore between a letter and an adjacent digit). Frontend variant strings aligned on the serde output. `this_year` and `all_time` were unaffected.
- Autostart at Windows logon now starts Parla in tray-only mode (keyboard hook active, main window hidden) instead of popping the main window on every boot. The autostart plugin registers the Run entry with a `--minimized` flag, the main window is created hidden in `tauri.conf.json`, and the setup hook shows it on demand when the flag is absent (manual launch). A one-shot migration on first 0.3.2 boot re-writes the Run registry entry for users who had autostart enabled in 0.3.0/0.3.1, so they get the new behavior at the next Windows logon without having to toggle autostart manually.

## [0.3.1] - 2026-05-13

Bug-fix release for the custom recording shortcut (issue #3).

### Fixed
- Custom shortcut recorder now ignores standalone modifier keypresses (Ctrl, Shift, Alt). Pressing Ctrl alone used to be captured as "Ctrl + Ctrl" because WebView2 emits the generic VK codes (0x10/0x11/0x12) which were missing from the recorder's modifier filter, so the modifier passed through as if it were a final key. With those VKs added, a combination like Ctrl + F can now be recorded correctly.
- Custom shortcut recorder now rejects standalone text-producing keys (letters, digits, Space, ...) and shows an inline error. A bare key like F would otherwise trigger the recorder on every keystroke in any text field. Standalone keys are still allowed for non-textual keys (F1-F24, Pause, PrintScreen, Insert, Delete, Home, End, PageUp/Down).
- Recorded custom combination is now editable: the displayed combo in Settings is a clickable button that re-opens the recorder. Previously, once a combination was captured, the only way to change it was to switch back to a modifier-only option or reset all hotkey settings.

## [0.3.0] - 2026-05-10

Major catch-up with VoiceInk: three new cloud STT providers, a real
dictation language picker, per-model speed/accuracy ratings, and a
per-model performance dashboard.

### Added
- xAI Grok speech-to-text cloud provider. Batch via `POST https://api.x.ai/v1/stt` (multipart with the `file` part last, per xAI docs) and real-time streaming via WebSocket `wss://api.x.ai/v1/stt` with raw 16-bit LE PCM frames at 16 kHz, `endpointing=800` (matches LLMkit `XAIStreamingClient`). API key stored under the keychain user `xAIAPIKey`. New `grok-stt` entry in the cloud catalog with the 25 languages declared by VoiceInk `XAIProvider.swift` plus auto-detect.
- Cartesia Ink Whisper streaming-only cloud provider. WebSocket `wss://api.cartesia.ai/stt/websocket` with `model`, `language`, `encoding=pcm_s16le`, `sample_rate=16000` and `cartesia_version=2026-03-01` query params, authenticated via the `X-API-Key` header (no Bearer). No auto-detect: when the user picks "Auto-detect", Parla falls back to `en` (matches LLMkit `CartesiaStreamingClient`). `finalize` flush + `done` close. New `ink-whisper` catalog entry with 100 languages from VoiceInk `CartesiaProvider.swift`. API key stored under `cartesiaAPIKey`.
- AssemblyAI Universal cloud provider with batch and real-time streaming. Two catalog entries: `universal-3-pro` (highest accuracy with auto-detect, fallback to `universal-2`) and `universal-streaming` (faster Universal-2). Batch follows the upload + create + poll flow (`POST /v2/upload` -> `POST /v2/transcript` -> `GET /v2/transcript/{id}` until `status=completed`, with `speech_models` mapping, `language_code` or `language_detection`, and `keyterms_prompt` for the user dictionary). Streaming via WebSocket `wss://streaming.assemblyai.com/v3/ws` with model-specific query params (Universal-3 Pro vs Universal-Streaming-English/Multilingual selected from the active dictation language), 1.6 kB chunk buffering before sending (AssemblyAI minimum), `Begin` handshake, `Turn` event accumulation that only commits formatted turns or new turn orders (mirrors LLMkit `lastCommittedTurnOrder`), and `Terminate` flush on commit. Custom vocabulary normalized identically to LLMkit (trim, max 50 chars, max 6 words, dedup case-insensitive, capped at 100 entries). API key stored under `assemblyAIAPIKey`. Languages: 6 + auto-detect from VoiceInk `AssemblyAIProvider.swift` realtime list.
- Dictation language selector on the AI Models page, filtered by the languages supported by the active model (Whisper, Parakeet or cloud). Replaces the previously inert `whisper_language` store key with a real UI: each catalog entry now declares its supported ISO codes (per-provider lists ported from VoiceInk `LanguageDictionary.swift` and `Cloud/*Provider.swift`). "Auto-detect" surfaces explicitly when the active model supports it; the pipeline coalesces it back to `None` before calling whisper or any cloud provider. Persisted under the legacy key `whisper_language` (Power Mode profiles already snapshot/restore it).
- Speed and accuracy ratings on every model card (Whisper, Parakeet and cloud), shown as five colored dots (green / yellow / orange / red) plus a numeric score. Values mirror VoiceInk `TranscriptionModelRegistry.swift` and the per-provider speed/accuracy declared in each `Cloud/*Provider.swift`.
- Per-model performance dashboard on the Dashboard page. Shows session count, average audio duration, average processing time and a real-time speed factor (`avg audio / avg processing`) for each transcription model used in the selected period (last 7 days / last 30 days / this year / all time). A second grid shows the average enhancement duration per LLM. Mirrors VoiceInk `Views/Metrics/ModelPerformancePanel.swift`. Aggregation runs as a single SQL `GROUP BY` over the existing `transcriptions` table, no extra `SessionMetric` store and no migration needed.
- Two installer variants produced by the CI release workflow: CPU (canonical, auto-update capable) and CUDA (NVIDIA GPU acceleration via cuda-whisper + cuda-llama + cuda-onnx features).
- `cuda` Cargo meta-feature enabling all three CUDA sub-features at once.
- Auto-updater via GitHub Releases with `tauri-plugin-updater`.
- CI release workflow signing artifacts with `TAURI_SIGNING_PRIVATE_KEY`.
- Internationalization (i18n) infrastructure with English, French and Spanish locales.
- Language selector in the Settings panel.
- Prompt detection from trigger words in transcripts (parity with VoiceInk `PromptDetectionService`).
- Multi-format clipboard backup/restore on Windows (images, files, HTML, RTF).
- `transcription/engine.rs` module mirroring VoiceInk `VoiceInkEngine.swift`.
- HTTP timeout helpers for all batch cloud providers + WebSocket handshake timeout for streaming providers.
- URL validator for user-configurable endpoints (Custom OpenAI-compat, Ollama).
- `source:changed` event replacing UI polling in the AI Models panel.
- Unit tests for hotkeys state machine, cloud catalog, enhancement helpers, prompt detection, word replacement, xAI / Cartesia / AssemblyAI streaming protocol handlers and AssemblyAI keyterms normalization (88 tests total).

### Changed
- Restrictive CSP on the webview (`default-src 'self'` baseline with targeted allowances).
- `parking_lot::Mutex` unified across the backend (previously one site used `std::sync::Mutex`).
- `TranscriptionSource` type extracted to `src/lib/tauri.ts` (was duplicated in two panels).
- README rewritten in English with VoiceInk-inspired structure.

### Removed
- Unused `thiserror` dependency.

### Fixed
- Toggle mode hotkey never ending a recording via press (now sets hands-free on release, matching VoiceInk).
- Cloud transcription providers hanging indefinitely on network failure (120s timeout + 15s connect timeout).
- Word replacement now applies longest rules first, so a shorter rule no longer cannibalizes a more specific one (e.g. "good" no longer breaks "good morning"). Variants inside a single CSV rule are sorted longest-first as well. Boundary regex switched from `\b` to lookarounds `(?<![a-zA-Z0-9])...(?![a-zA-Z0-9])` so punctuation acts as a word boundary and `_` is no longer treated as a word character. Mirrors VoiceInk commit 620a843.

## [0.1.0] - 2026-04-17

Initial internal release. First installer.
