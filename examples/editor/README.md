# ليک · Edit a Pashto text file

Use a disposable copy of an existing UTF-8 text file on Ubuntu. Install GTK 3 with PyGObject and Pashto fonts. From this project directory with the matching development compiler on PATH, run

```sh
jaba jor kra --offline -o text
printf 'سلام\n' > 'زما ليک.txt'
/usr/bin/python3 editor.py 'زما ليک.txt'
```

The GTK window provides right-to-left editing without a session timer. Tab moves to the save button. Shift+Tab returns to the text. Ctrl+S saves. Esc closes the window and requests confirmation before discarding edits. Use your desktop input method to enter Pashto. With GTK simple input, press Ctrl+Shift+U, type 067e and press Enter to insert پ.

The [Jaba program](src/main.jaba) reads and saves the document. The [window](editor.py) sends it a snapshot and edited bytes through a private temporary directory. Existing line endings and combining marks are retained when left alone. A changed file produces a checked error and leaves edits visible. If that happens, copy your edits elsewhere and reopen the changed file before merging.

Use only regular files you own in trusted directories. The 16 MiB file limit applies. Saving replaces the file with a new one using temporary-file permissions. Extended metadata may be lost. Another writer can still race between the comparison and the rename. If a helper times out, check the destination before retrying. No autosave, backup or collaborative lock is provided.

## Optional media and device checks

With FFmpeg installed, `./text video sample.mkv` prints JSON metadata for the first video stream of a local Matroska file. Use a trusted fixture. This command uses a separate argument list, a file-only protocol allowlist and a five-second deadline. It does not play video or open a camera. A missing tool or invalid container returns a checked failure. The editor itself does not require FFmpeg.

The [virtual test](../../tests/editor.py) uses Xvfb, xdotool, GTK simple input, synthetic data and two silent FFV1 frames. Run it only on a private display through [the optional workflow](../../.github/workflows/gtk-editor.yml). The existing device tests use SDL dummy audio. No physical display, native Pashto keyboard, assistive technology, camera, speaker or microphone result is inferred. Browser practice cannot start these providers.

GTK 3, PyGObject, fonts and FFmpeg come from the host packages. Consult their installed copyright and build notices before packaging. They are absent from the Jaba base requirements.
