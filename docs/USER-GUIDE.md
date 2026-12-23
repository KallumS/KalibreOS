# Using KalibreOS

Putting it on a stick: [INSTALL.md](INSTALL.md).

## The bar

![The desk](pictures/desk.png)

From the top: **KalibreOS** (updates, installing, locking, turning off), the time, **sound** (the number is the delay), **AI**, then **Apps**, **Explorer**, **Settings**, and your apps. A yellow mark at the edge means an app is open. Apps fill the desk; press one in the bar to bring it to the front.

| Keys | |
|---|---|
| Super + Tab | The next window |
| Super + Q | Close the window |
| Super + F | Fill the desk, or don't |
| Super + E | Explorer |
| Super + , | Settings |
| Super + L | Lock |
| Print Screen | A picture of the screen, into Pictures |

(Super is the Windows key.)

## Sound

Plug an interface in and it's ready. There's nothing to install and no driver to choose.

**The buffer** looks after itself: it starts at 64 samples and goes up only if the computer can't keep up. Choose a number yourself and it stays there. If you hear clicks, go back to **Automatic**.

**Connections…** joins any app, instrument or input to any other. Choose where the sound is from at the left; press where it's to go at the right. It's remembered.

![Connections](pictures/patchbay.png)

## Files

![The Explorer with a drum loop open](pictures/explorer.png)

- **The triangle** (or Space) opens a file where it is: play it, watch it, read it. As many at once as you like.
- **Double-click** opens it in its app.
- **Folders** is your files as you keep them. **Kinds** is what they are: drum loops, invoices, artwork. **Connections** is what they go with: a project, a person, an app, a day.
- **Search** takes what you'd say: “drum loop 96”, “invoice June”.
- If it's got a file wrong, open it and press **Correct…**.
- Ctrl + Z, or **Undo** in the message at the top, takes back the last move, rename or Bin.

![What goes with a project](pictures/connections.png)

## Apps

**Apps › Add an App…** takes:

- a **Windows** program (`.exe`, `.msi`). The first opening takes a minute or two. An installer runs then; after that the app opens. In its sound settings choose ASIO, then WineASIO.
- a **Linux** program (`.AppImage`)
- a **web** address
- a name from **Flathub**, such as `org.audacityteam.Audacity`
- `container:debian`: somewhere to build software. It sees only its own folder, in Workshops.

**Plug-ins** in your Home's `.vst3` or `.lv2` folder open by themselves too, from Settings › Apps.

## Permission

![Permissions](pictures/permissions.png)

An app can't hear your microphone, see your camera, use the network or open your folders until you say so. It asks at the top of the screen. **Allow Once** lasts until it closes. Change your mind in Settings › Permissions; it's felt the next time the app opens.

## An AI

Switch it on under **AI** in the bar, and follow Settings › AI Control to connect one. It asks before each change. **Stop** ends it at once. What it did is in Settings › Activity.

## Updates

**KalibreOS › Updates…**. It gets the update while you work, and starts it the next time you restart. If it doesn't start well, the computer goes back to the one before by itself, and says so; if you'd just rather have the old one, **Go Back to the Build Before**.

## Putting it on a drive

**KalibreOS › Install on a Drive…**, from the stick. **It erases the whole drive you choose.** The password you type unlocks the drive and the screen. A computer with a security chip (most since 2016) unlocks the drive for you; others ask for it at start-up too. Nobody can get it back for you.

## If something's wrong

- **It didn't start.** Turn it off and on: after three tries it goes back a build. Or hold Space as it starts, and choose one.
- **An app misbehaves.** Close it from its window. It can't have harmed anything else.
- **No sound.** Press the sound button: is the right output yellow, and not muted?
