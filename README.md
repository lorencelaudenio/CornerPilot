# Corner Pilot

![Corner Pilot](docs/hero.png)

![Main window](docs/settings.png)

A native Windows desktop app written in Rust. Rest the pointer in a corner of the primary display to trigger its configured action, and assign the four corners from one compact window.

## Build and run

Install the Rust stable toolchain with the Windows MSVC target and the Microsoft C++ Build Tools (including the Windows SDK). Then open PowerShell in this folder and run:

    cargo build --release
    .\target\release\corner-pilot.exe

The executable can be copied to another Windows machine of the same architecture. No third-party Rust crates are required.

## Hot corners

The main window shows the four corners of a screen. Click a corner to open its action menu:

- Launch Application
- Screenshot Desktop
- Screenshot Active Window
- Show Action Menu
- Open File
- Open Folder
- Lock Workstation
- Show Desktop
- Browse...

Launch Application, Open File and Open Folder use the native Windows file picker. Browse... picks an .exe and assigns Launch Application with that path. A corner shows its assigned action, or the executable file name such as notepad.exe. Unconfigured corners show "Click to configure", and configured corners get a blue indicator. Assignments save immediately.

Hold time ranges from 100 to 5000 milliseconds and defaults to 500. The pointer must stay in the 5-pixel corner zone for the hold time. Move out of the corner before it can trigger again.

When a corner action triggers, a blue glow pops in that corner and fades out, a neon frame pulses around the screen edges, a toast names the running action, and screenshots play a shutter sound.

## Screenshots

Screenshot Desktop captures the display under the pointer. Screenshot Active Window captures the foreground window. Files are PNG and saved in %USERPROFILE%\Pictures\CornerPilot, one new file per capture.

A preview appears at the bottom left with Keep and Discard buttons; Discard deletes the file. Click the preview image to open the file in the default picture viewer. The preview hides after 15 seconds, which keeps the file. Protected content may appear black due to Windows capture restrictions. The app does not automatically delete screenshots.

## Settings

Hold time, Run at Windows startup, and Save settings. Settings are stored under %LOCALAPPDATA%\CornerPilot\settings.txt.

Minimize the settings window to keep the app running. Closing the window exits the app.

## Run at startup

The Run at Windows startup toggle creates or removes a shortcut at:

    %APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\CornerPilot.lnk

The shortcut starts Corner Pilot with the --startup argument, so it runs hidden in the background with hot corners active. The toggle reflects the actual shortcut, not a saved flag. Disabling deletes only the shortcut.

Manual alternative: press Win+R, type `shell:startup`, press Enter, and put a shortcut to `corner-pilot.exe` in the folder that opens.

When Windows starts the app, no window is shown. Start corner-pilot.exe again to open and center the settings window; only one instance runs at a time.

## Scope

Corner detection uses a 5-pixel zone at each corner of the primary display. Other displays can still be captured when the pointer is on them. Application paths are launched without command-line arguments.

## License

MIT, see LICENSE.

## Support

If Corner Pilot is useful to you, you can [buy me a coffee](https://buymeacoffee.com/lorencelaudenio).
