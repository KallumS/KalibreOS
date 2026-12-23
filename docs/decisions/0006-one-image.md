# 0006. One image, for a stick and a drive

## Asked
Installable on a drive, or portable from a thumb stick.

## Decision
The same system for both. It finds its root on the drive it was started from, so there's no “live” version that behaves differently. What you tried on the stick is exactly what's installed. The stick keeps your work and grows to its full size the first time it starts.

An installed drive is encrypted (LUKS2). The computer's security chip (TPM 2) holds the key when there is one, and the password opens it otherwise. A stick **isn't encrypted**: it can't ask for a password before anyone's chosen one.

## What it costs
PCs only (UEFI, 64-bit Intel or AMD): not Apple silicon Macs. Secure Boot has to be off until the image is signed for it, so the chip's promise is weaker than it could be.
