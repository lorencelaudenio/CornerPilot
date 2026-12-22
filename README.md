# Corner Pilot

![Corner Pilot](docs/hero.png)

![Settings window](docs/settings.png)

A native Windows desktop app written in Rust. Rest the pointer in a corner of the primary display to trigger its configured action.

## Build and run

Install the Rust stable toolchain with the Windows MSVC target and the Microsoft C++ Build Tools (including the Windows SDK). Then open PowerShell in this folder and run:

    cargo build --release
    .\target\release\corner-pilot.exe

The executable can be copied to another Windows machine of the same architecture. No third-party Rust crates are required.

## Settings

Choose an action for each corner, enter an executable name or full path for Launch application, or use Browse to pick an exe, and select Save settings. Hold time ranges from 100 to 5000 milliseconds. The Run at Windows startup checkbox adds or removes a startup entry when you save. Move out of the corner before triggering it again. When a corner action triggers, a blue glow pops in that corner and fades out, and a neon frame pulses around the screen edges. A toast in the middle of the screen names the running action, such as Opening notepad or Taking screenshot.

The defaults are Notepad at top left, disabled at top right, desktop screenshot at bottom left, and an action menu at bottom right. The menu offers Notepad, screenshot, and settings.

Minimize the settings window to keep the app running. Closing the window exits the app. Settings are saved under %LOCALAPPDATA%\CornerPilot\settings.txt.

## Run at startup

To start Corner Pilot with Windows, use either method:

1. In the app: open the settings window, check Run at Windows startup, then select Save settings. This adds a startup entry named CornerPilot under HKCU\Software\Microsoft\Windows\CurrentVersion\Run. Uncheck it and save to remove the entry.
2. Manually: press Win+R, type `shell:startup`, press Enter, and put a shortcut to `corner-pilot.exe` in the folder that opens.

The app has no tray icon, so it stays running only while the settings window is minimized.

Screenshots capture only the display under the pointer, so a multi-monitor setup saves one screen, not the whole desktop. Files are PNG and saved in %USERPROFILE%\Pictures\CornerPilot. Each capture creates a new file. A preview appears at the bottom left with Keep and Discard buttons; Discard deletes the file. Click the preview image to open the file in the default picture viewer. The preview hides after 15 seconds, which keeps the file. Protected content may appear black due to Windows capture restrictions. The app does not automatically delete screenshots.

## Scope

Corner detection uses a 5-pixel zone at each corner of the primary display. Other displays can still be captured when the pointer is on them. Application paths are launched without command-line arguments.

## License

MIT, see LICENSE.

## Support

If Corner Pilot is useful to you, you can [buy me a coffee](https://buymeacoffee.com/lorencelaudenio).
