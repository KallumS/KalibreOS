# Getting KalibreOS onto a thumb stick

You need a PC (made since about 2012, with an Intel or AMD processor), and a thumb stick of 16 GB or more. A fast USB 3 stick makes a big difference. Everything on the stick is erased.

1. Download `KalibreOS-N.img.zst` below, where N is the build. If it's in pieces (`.zst.0`, `.zst.1`), get them all, then join them. On Windows, in the folder they're in: `copy /b KalibreOS-N.img.zst.0+KalibreOS-N.img.zst.1 KalibreOS-N.img.zst`. On a Mac or Linux: `cat KalibreOS-N.img.zst.* > KalibreOS-N.img.zst`.
2. Write it to the stick with [balenaEtcher](https://etcher.balena.io) or, on Windows, [Rufus](https://rufus.ie). Both take the file as it is.
3. Restart the computer with the stick in, and choose the stick from its start-up menu (often F12, F11, F9 or Esc as it turns on).
4. If the computer says the stick isn't trusted, switch **Secure Boot** off in its settings. KalibreOS isn't signed by Microsoft.

That's all. It runs from the stick, uses the whole of it, and keeps your files and settings there. It doesn't touch the computer it's in.

To put it on a computer's own drive, press **KalibreOS** at the top of the bar, then **Install on a Drive…**. That drive is erased and encrypted.
