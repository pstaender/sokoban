## Sokoban

<img width="320" height="320" alt="icon" src="https://github.com/user-attachments/assets/e384e922-a00f-44cc-b0ff-9eb6ff4d6d83" />

## Screenshots

<img width="1392" height="944" alt="Bildschirmfoto 2026-12-08 um 21 33 58" src="https://github.com/user-attachments/assets/bb7f19ba-6f06-431a-afb5-d5431b00973a" />

<img width="1392" height="944" alt="Bildschirmfoto 2026-12-08 um 21 33 37" src="https://github.com/user-attachments/assets/68662e6f-2e8f-4c5a-9477-4f1ff79dab90" />

## Level files

Choose **LOAD LEVELS** on the title screen to open another level collection (`.sok`, `.txt` or `.xsb`) without restarting. Up/down picks an entry, Enter opens a folder or loads a file, Left goes to the parent folder and Esc goes back. A level file can also be named on the command line: `boxworks my-levels.sok`.

## Build a standalone executable

```sh
./build.sh                          # embeds levels.sok and boxworks.cfg
./build.sh my-levels.sok my.cfg     # embeds other files
./build.sh -- --target x86_64-apple-darwin   # extra cargo arguments after --
```

The result is `dist/boxworks`, which runs without any other files. A level file named on the command line still replaces the built-in levels, and a `boxworks.cfg` in the folder the game runs from replaces the built-in settings. The options screen saves to that file.

## Hint

For educational purpose only.
