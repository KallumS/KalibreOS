# Getting KalibreOS onto a thumb stick

You need:

- **A PC** made since about 2012, with an Intel or AMD processor. Not a Mac.
- **A thumb stick** of 16 GB or more. A fast USB 3 one makes a big difference. **Everything on it is erased.**

## 1. Download it

- From [Releases](https://github.com/KallumS/KalibreOS/releases), if there's one there: every file whose name starts with `KalibreOS-`.
- Or the newest build: sign in to GitHub, open [Actions › Build](https://github.com/KallumS/KalibreOS/actions/workflows/build.yml), choose the top one with a green tick, and under **Artifacts** press the one called **KalibreOS-** and a number. It's about 4.6 GB, comes as a `.zip`, and is kept for 14 days. Unzip it.

## 2. Join the pieces

It comes in pieces, ending `.0`, `.1` and so on. Join them in the folder they're in, with your build's number for N:

- **Windows** (Command Prompt), with one `+` and name for each piece: `copy /b KalibreOS-N.img.zst.0+KalibreOS-N.img.zst.1+KalibreOS-N.img.zst.2 KalibreOS-N.img.zst`
- **Mac or Linux** (Terminal): `cat KalibreOS-N.img.zst.* > KalibreOS-N.img.zst`

If there's one file, with no number at the end, it's whole already.

## 3. Write it to the stick

Use [balenaEtcher](https://etcher.balena.io), or [Rufus](https://rufus.ie) on Windows. Choose the `.img.zst` file, choose the stick, start. There's no need to unpack it first. Copying the file onto the stick isn't enough.

## 4. Start from it

1. Put the stick in and restart the computer.
2. As it turns on, press the key for its start-up menu: often **F12**, **F11**, **F9** or **Esc**.
3. Choose the stick.

If the computer says the stick isn't trusted, switch **Secure Boot** off in its settings (often **F2** or **Del** as it turns on). KalibreOS isn't signed by Microsoft.

The first start is slower, as it grows to fill the stick. Then this is the desk:

![The desk](pictures/desk.png)

It runs from the stick and keeps your files and settings there. It doesn't touch the computer it's in. **A stick isn't encrypted.**

## 5. On a drive of its own, if you like

Press **KalibreOS** at the top of the bar, then **Install on a Drive…**. **All of that drive is erased**, then encrypted.

![The Install page](pictures/install.png)

Next: [Using KalibreOS](USER-GUIDE.md).
