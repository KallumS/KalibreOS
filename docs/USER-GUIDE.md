# Using KalibreOS

![The desk: the bar at the left, the sound panel open, and an app asking to hear the microphone](pictures/desk.png)

1. [Starting](#1-starting)
2. [The bar and the desk](#2-the-bar-and-the-desk)
3. [Sound](#3-sound)
4. [Joining apps together](#4-joining-apps-together)
5. [Files](#5-files)
6. [Apps](#6-apps)
7. [Kalibre and plug-ins](#7-kalibre-and-plug-ins)
8. [Permission](#8-permission)
9. [Letting an AI in](#9-letting-an-ai-in)
10. [Network and Bluetooth](#10-network-and-bluetooth)
11. [Making it yours](#11-making-it-yours)
12. [Updates, and going back](#12-updates-and-going-back)
13. [Putting it on a drive](#13-putting-it-on-a-drive)
14. [Every key](#14-every-key)
15. [When something goes wrong](#15-when-something-goes-wrong)

## 1. Starting

Putting KalibreOS on a thumb stick is in [INSTALL.md](INSTALL.md). Start the computer from the stick and the desk appears. There's nothing to set up. The first start is slower than the rest: it grows to fill the stick.

Your files and settings are kept on the stick, and the computer you put it in isn't touched. **A stick isn't encrypted**: whoever finds it can read it. KalibreOS on a drive is (part 13).

## 2. The bar and the desk

<img src="pictures/bar.png" alt="The bar" width="76" align="right">

From the top:

- **KalibreOS**: updates, installing, activity, lock, sleep, restart, turn off.
- **The time.**
- **Sound**: the number is how long one buffer lasts, in milliseconds.
- **AI**: a dot means an AI may use the computer.
- **Apps**, **Explorer** (your files) and **Settings**.
- **Your apps.** A mark at the edge means it's open. Press it to open it, or bring it to the front.

Apps fill the desk, one in front at a time. Double-click the title at the top to make a window smaller, then drag it by the title. Windows programs open at the size they were made for.

Everything that needs you comes at the **top** of the screen: questions, messages, warnings. The strong colour (yellow, to begin with) means one thing: **on**.

| KalibreOS | Apps |
|---|---|
| <img src="pictures/panel-kalibreos.png" alt="The KalibreOS panel" width="360"> | <img src="pictures/panel-apps.png" alt="The Apps panel" width="360"> |

## 3. Sound

Plug an interface in and it's ready. There's no driver to install or choose, and nothing to set in each app.

<img src="pictures/panel-sound.png" alt="The sound panel" width="400">

Press **Sound** in the bar for the usual things: the buffer, which output, how loud, what's playing. **Late** counts the times sound wasn't ready when it was due; each can be a click.

**The buffer** is how much sound is prepared at a time. Smaller is quicker to answer when you play; bigger is easier on the computer. **One Buffer** is how long that lasts. The delay you hear, from playing a note to hearing it, is longer: sound waits for a buffer going in and another coming out, and your interface and its cable add their own. It can be [measured](#the-real-delay).

- **Automatic** starts at 64 samples (1.3 ms of sound), goes up when the computer can't keep up, and tries smaller again once it's been quiet for ten minutes. Leave it here.
- Choose a number, 16 to 1024, and it stays there, clicks or not.

**Recording Lock** keeps the buffer and the rate as they are, whoever or whatever would change them. Switch it on before a take: changing either restarts your interface, which would leave a gap. The buffer can't grow while it's on, so choose one with room to spare first. It's off again when the computer next starts.

If your interface isn't running at the rate or buffer you chose, the sound panel says so, and what to choose instead.

### The real delay

**Settings › Sound › Delay** measures how long sound takes to go out through your interface and come back in. That's also how long after you play or sing you hear it back through an app.

1. Turn your speakers and headphones right down.
2. On the interface, switch off **direct monitoring** and **phantom power** (48V). With a cable from an output to an input, direct monitoring can howl.
3. Join an output to an input with a cable, and choose those two in Settings.
4. Close other music apps, then press **Measure the Delay**. Five short bursts of hiss are played.

It's kept for that interface, buffer and rate. Choose another buffer and measure again to compare them. What the input hears is thrown away as soon as it's been measured.

**Settings › Sound** has the rest: the rate (48 kHz to begin with; 44.1 to 192), and every output and input with its own level and **Mute**. Press an output or input to use it for every app that hasn't chosen another.

![Settings, Sound](pictures/sound.png)

## 4. Joining apps together

**Connections…**, in the sound panel, sends any app, instrument or input to any other. A synth into Kalibre, the browser into Kalibre, one app into two.

![Connections](pictures/patchbay.png)

1. Choose **Sound** or **MIDI**.
2. At the left, press where it comes **from**.
3. At the right, press where it's to **go**. Press again to part them.

They stay in time to the sample, and nothing's added to the delay. A connection is remembered, and made again when both are next open.

## 5. Files

Press **Explorer**.

![The Explorer with a drum loop open in the list](pictures/explorer.png)

### See inside without opening

Press the **triangle** by a file, or choose it and press Space. It opens there in the list, as many at once as you like. Press again to close it.

| | |
|---|---|
| ![A song](pictures/view-song.png) | ![A film](pictures/view-film.png) |
| **A Kalibre song**: its tracks, tempo and what it uses | **A film**: plays in place |
| ![MIDI](pictures/view-midi.png) | ![A PDF](pictures/view-pdf.png) |
| **MIDI**: its notes | **A PDF**: its pages |

**Sound** shows its waveform, plays and loops. **Text** shows itself, and so do **pictures**, camera raw, HEIC and Photoshop too:

<img src="pictures/view-picture.png" alt="A picture open in the list" width="520">

Word and Excel files don't open in place yet.

**Double-click**, or Return, opens a file in its app.

### Three ways to look

**Folders** is your files as you keep them.

**Kinds** is what they are. KalibreOS listens to and reads your files, so it knows a drum loop from a bass line, and an invoice from a contract, whatever they're called.

![Kinds](pictures/kinds.png)

**Connections** is what goes with what, by project, person, app or date. Press a song's project to see every take it uses.

| ![Connections, by project](pictures/connections.png) | ![Connections, by person](pictures/connections-people.png) |
|---|---|

All of this happens on your computer, with no network, and never changes a file. If it's got one wrong, open it in the list, press **Correct…** and say what it is. It's remembered.

### Search

Type what you'd say: “drum loop 96”, “invoice June”.

![Search](pictures/search.png)

### Moving, renaming, throwing away

- Drag files onto a folder, in the list or at the left.
- Ctrl-click chooses several.
- **Rename…** (F2), **New Folder**, **Move to Bin** (Delete).
- **Undo** in the message at the top, or Ctrl + Z, takes the last one back.

## 6. Apps

**Browser**, **Kalibre**, **Player** (film and sound), **Text Editor** and **Workshop** come with it. To add another, double-click it in the Explorer, or use **Apps › Add an App…**:

![Settings, Apps](pictures/apps.png)

| What | How |
|---|---|
| A **Windows** program | Its `.exe` or `.msi` |
| A **Linux** program | Its `.AppImage` |
| A **web** page, as an app | Its address, from `https://` |
| One from **Flathub**, the big library of Linux apps | Its whole name, such as `org.audacityteam.Audacity`. Each app's page on flathub.org has it, at the end of the address. The first can take a few minutes: it brings up to 2 GB that later ones share. |
| **Somewhere to build software** | `container:debian`, or `container:fedora` and so on. It sees only its own folder, in Workshops. |

**Remove…** takes one out. What it kept goes to the Bin.

### Windows programs

![A Windows program on the desk](pictures/windows-app.png)

- The **first** opening takes up to a minute, while Windows is made ready for it.
- Leave the `.exe` where it is: that's what's opened. If it's an installer, it runs the first time, and after that the app itself opens.
- For the shortest delay, choose **ASIO**, then **WineASIO**, in the program's sound settings.
- Many work. Those with strong copy protection often don't. It must be a 64-bit program to use ASIO.

## 7. Kalibre and plug-ins

![Kalibre 1.0.0 as it opens](pictures/kalibre.png)

Kalibre is in the bar. The first time, it asks for your microphone, network and Music folder. Say **Allow** to all three, or it can't record or save there.

It then asks where your samples are: **Choose Folders…**, or **Not Now**. Behind that is its start screen: **New Project…**, **Open…**, or **Close** for an empty song. Untick **Show at Start** to skip it.

Drag plug-ins into **Plug-ins** in the Explorer: into **VST3**, **CLAP** or **LV2**, by kind. They must be made for Linux. Then in Kalibre choose **File › Settings › Plug-in Manager…** and press **Scan for New Plug-ins**.

![A reverb on a track in Kalibre](pictures/plug-in.png)

**VST3 and LV2 plug-ins also open by themselves**, with no DAW: press **Open** by one in **Settings › Apps**, at the bottom. Join it to your keyboard in Connections.

Plug-ins often come in a `.zip`, which the Explorer can't open yet. Workshop can: move the file into Workshops › workshop, open **Workshop** from Apps, and type `apt update && apt install -y unzip && unzip '*.zip'`. What was in it appears in the same folder.

## 8. Permission

An app begins able to play sound and see its own folder, and nothing else. When it wants more, it asks:

![An app asks to hear the microphone](pictures/question-app.png)

- **Allow**: from now on.
- **Allow Once**: until it closes.
- **Don't Allow**: no, and it won't ask again. No answer in two minutes is a no, that once.

Change your mind in **Settings › Permissions**. An app feels it the next time it opens.

![Settings, Permissions](pictures/permissions.png)

A file you open in an app is given to that app, and only that file.

## 9. Letting an AI in

Off until you switch it on. Then an AI you connect can find files, open apps, join sound together and use the screen.

<img src="pictures/panel-ai.png" alt="The AI panel" width="400">

1. Press **AI** in the bar and switch on **Let an AI use this computer**.
2. Press **Connect an AI…** and follow the page. For Claude Code, press **Copy** and paste the line into a terminal on this computer, such as Workshop's.

![Settings, AI Control](pictures/ai-control.png)

It can always look at what isn't private: apps, file names, sound. Before it changes anything or reads inside a file, it asks. There's no “always” for an AI:

![An AI asks to connect sound](pictures/question-ai.png)

**Stop**, in the panel, ends it at once. Everything it did is in **Settings › Activity**, under its name. **Keep the key to yourself**: with it, any program on this computer can do what you let an AI do.

## 10. Network and Bluetooth

A cable works when it's plugged in. For Wi-Fi, choose a network in **Settings › Network**.

![Settings, Network](pictures/network.png)

For Bluetooth, put the device in its pairing mode, then **Settings › Bluetooth › Connect**. Its sound arrives late, often by 150 ms or more. Use a cable to play or record.

![Settings, Bluetooth](pictures/bluetooth.png)

## 11. Making it yours

**Settings › Appearance**: 20 themes, text from 100% to 200%, and whether things fade. Click a theme to use it. Apps are told whether it's light or dark when they're next opened. Kalibre has the same themes, chosen in its own View menu.

**Make your own.** Click the theme that's nearest, then **New Theme…**. Choose a part on the left (Window, Panels, Buttons, Highlight…), then pick its colour from the square and the strip, or type its code. Settings shows it as you go; everything else follows when you click **Save**. Words always stay readable: a shade that would hide them is moved a little. **Edit…** and **Delete…** are for your own themes only.

![Making a theme](pictures/theme-creator.png)

Each is a file ending in `.kalibretheme`, in `~/.local/share/kalibre/Themes`. A theme made in Kalibre on any computer works here once its file is in that folder.

| ![Settings, Appearance](pictures/appearance.png) | ![The Explorer in Silver Lagoon, a light theme](pictures/silver-lagoon.png) |
|---|---|

**Settings › Keyboard and Time**: the keyboard's language, with somewhere to try it, and your time zone.

![Settings, Keyboard and Time](pictures/keyboard.png)

**Settings › Files** says how much KalibreOS knows about your files. **Look Again** makes it look now.

![Settings, Files](pictures/files.png)

**Settings › Activity** is what every app, the system and any AI did. **Prove Nothing's Changed** checks no line has been altered.

![Settings, Activity](pictures/activity.png)

## 12. Updates, and going back

**KalibreOS › Updates…**, then **Check for Updates**. It comes in while you work, and starts the next time you restart.

![Settings, Updates](pictures/updates.png)

If the new build doesn't start well, the computer goes back to the one before by itself, and says so. If it starts and you'd still rather have the old one, press **Go Back to the Build Before**. Your files aren't touched either way.

Updates begin once their key has been made ([FEATURES.md](FEATURES.md#yours-to-do)). Until then, write the new build to the stick. **That erases the stick**, so copy your files off first.

## 13. Putting it on a drive

Started from the stick, **KalibreOS › Install on a Drive…**.

![Settings, Install](pictures/install.png)

1. Choose the drive. **All of it is erased**, Windows and all. One that's in use can't be chosen: restart the computer to free it.
2. Type your name, and a password of 8 characters or more, twice.
3. **Install…**. Check the drive's name, size and serial number against its label, then **Erase and Install**. If a drive is plugged in or taken out while you're looking, you're asked to choose again.

   ![The last question before a drive is erased](pictures/install-sure.png)

4. When it says so, turn off, take the stick out, and turn on.

The drive is encrypted. In most computers made since 2016 a security chip unlocks it, and you type the password once, at the lock screen. Without a chip you're asked at start-up too. **Nobody can get the password back for you.** The files on the stick stay on the stick: copy over what you want.

## 14. Every key

**Super** is the Windows key.

| On the desk | |
|---|---|
| Super + Tab, or Alt + Tab | The next window |
| Super + Shift + Tab | The window before |
| Super + Q, or Alt + F4 | Close the window |
| Super + F | Fill the desk, or don't |
| Super + E | Explorer |
| Super + , | Settings |
| Super + L | Lock (once it's on a drive: a stick has no password) |
| Print Screen | A picture of the screen, into Pictures |
| Volume, mute and brightness keys | What they say |
| Tab, then Space or Return | Move between buttons, and press one |
| Escape | Close a panel |

| In the Explorer | |
|---|---|
| Up, Down | Choose a file |
| Space | See inside it, there in the list |
| Return | Open it |
| Alt + Left, or Backspace | Back |
| Ctrl + F | Search |
| F2 | Rename |
| Delete | Move to the Bin |
| Ctrl + A | Choose everything |
| Ctrl + Z | Undo |

## 15. When something goes wrong

**The computer starts Windows, or whatever it had.** Choose the stick from its start-up menu ([INSTALL.md](INSTALL.md)).

**It doesn't get to the desk.** After an update, let it try: it goes back by itself after three goes. To choose, hold **Space** as it starts. The top line is the newest; each below is one you had before. They're called “NixOS (Generation …)”, after what KalibreOS is built on.

![The start-up menu](pictures/start-up.png)

**The screen is locked.** Type the password and press Return. A stick has no password, so it never locks.

![The lock screen](pictures/lock.png)

**No sound.** Press **Sound**: is the right output chosen, and not muted? In a Windows program, is it set to WineASIO?

**Clicks.** Set the buffer to **Automatic**. If they stay, look at **Load** in the sound panel while they happen.

**Kalibre can't find a plug-in.** Is it in the right folder of Plug-ins, out of its `.zip`, and made for Linux? Then scan again.

**Kalibre, or another app, can't record.** **Settings › Permissions**: is its microphone on Don't Allow? Change it, then close the app and open it again.

**An app closed by itself.** A message says so. Nothing else is harmed; open it again from the bar.

**An app won't come from Flathub.** Check the whole name, capitals too, and the network.

**A file's called the wrong thing.** Open it in the list, **Correct…**.

**Something else.** Look in **Settings › Activity** for what happened just before.
