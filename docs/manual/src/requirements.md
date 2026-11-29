# Requirements and assumptions

## Requirements

- OxiGuitar 0.25 or later. Every plugin asks for plugin interface 3.0. See [the OxiGuitar manual](https://mateusrdp.github.io/oxiguitar/).
- Windows, macOS or Linux. Linux and Windows builds exist for x86_64 and ARM64.
- To hear a song you also need a plugin that plays scores and an audio output plugin. These plugins don't make sound.

## Assumptions

- The file really is Guitar Pro. Anything else is not opened.
- You are allowed to use the files you open. The plugins read what you give them and nothing else.
- Saving to .gp5 or .gp is enough for your purposes. There is no writer for Guitar Pro 3, 4 or 6.
