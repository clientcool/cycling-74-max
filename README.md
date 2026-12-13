<h1 align="center">Cycling 74 Max - Visual Programming for Interactive Media for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-1668b0?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><i>Cycling 74 Max - node-based patching, MSP audio, Jitter graphics, OpenGL</i></p>

<p align="center"><img src="./assets/cover.png" alt="Cycling 74 Max on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Setup Button</h2>

<p align="center">
  <a href="https://clientcool.github.io/cycling-74-max/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Cycling 74 Max

Cycling 74 Max is a node-based visual programming environment for interactive media, published by Cycling '74. It combines the Max patching language with MSP for audio signal processing and Jitter for matrix graphics and OpenGL rendering, and is used by musicians, artists, and researchers to build real-time installations, instruments, and prototypes.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 16 GB |
| GPU | Integrated graphics with OpenGL 2.1 | Discrete GPU with OpenGL 3.3 or newer |
| Storage | 2 GB free space | 10 GB free space, SSD |
| Audio | DirectSound or WASAPI device | Low-latency ASIO audio interface |

## Recipes

### Recipe 1: Build a simple sine tone patch

Generate a test tone to confirm MSP audio output is routed correctly.

1. Open Max and choose File > New Patcher to create an empty patcher window.
2. Type `cycle~` in the empty patcher, then click to place the object; a second click places a `*~` object.
3. Add `ezdac~` by typing it and clicking below, then patch `cycle~` into `*~` and `*~` into `ezdac~`.
4. Click the speaker icons on `ezdac~` to enable audio and start the tone.

**Gotcha:** If you hear nothing, open Options > Audio Status and confirm the correct output device is selected before assuming the patch is wrong.

### Recipe 2: Load a video into a Jitter matrix

Play a movie file inside a patcher using Jitter objects.

1. Create a new patcher and add `jit.movie @vol 0` plus a `jit.window` object.
2. Connect the left outlet of `jit.movie` to the left inlet of `jit.window`.
3. Type `read` in a message box, connect it to `jit.movie`, and enter a file path such as `read C:\media\clip.mov`.
4. Click the message box to load and display the movie in the window.
​
**Gotcha:** Jitter needs a codec that Windows Media Foundation supports; convert unusual formats to H.264 MP4 first if the movie loads as a blank frame.

### Recipe 3: Map MIDI CC to a parameter

Route a hardware controller knob to a synth parameter in real time.
​
1. Add `ctlin` to a patcher and open Options > MIDI Setup to enable your input device.
2. Connect the second outlet of `ctlin` (the controller number) to a `select` object set to your knob's CC number.
3. Patch the value outlet through `scale 0 127 0. 1.` into the frequency inlet of a `cycle~`.
4. Turn the physical knob and watch the number box update in the patcher.

**Gotcha:** `ctlin` outputs raw 0 to 127 values, so scale them yourself or you will overload frequency or gain inputs.

### Recipe 4: Record patcher output to a WAV file

Capture live MSP audio into a file for later use.

1. Insert a `record~` object and connect the signal you want to capture into its inlet.
2. Add a message box containing `open C:\audio\take1.wav` and connect it to `record~`.
3. Add message boxes `start` and `stop`, both connected to `record~`.
4. Click `open`, then `start`, play your patch, then click `stop` to finish the file.

**Gotcha:** `record~` writes only when the DSP chain is running, so verify audio is on before clicking `start`.

### Recipe 5: Package a standalone application

Export a finished patch as a Windows executable that runs without the editor.

1. Open the patch you want to distribute and choose File > Build Collective / Application.
2. Select "Application" as the build type and confirm the target platform is Windows.
3. Add any external files, movies, or samples under the "Include" tab so they are bundled.
4. Choose an output folder, click Build, and test the resulting `.exe` on a clean machine.

**Gotcha:** Third-party externals must be added manually to the build list, or the standalone will fail to open on machines without them installed.

### Recipe 6: Send OSC messages between Max and another app

Synchronize Max with a phone or tablet over the local network.

1. Add `udpsend 127.0.0.1 9000` and a message box such as `/trigger 1` connected to it.
2. On the receiving app, set the OSC port to 9000 and the host to your machine's LAN IP.
3. Add `udpreceive 9001` in Max with a `print` object to log messages coming back.
4. Click the message box and confirm the receiving app responds.
​
**Gotcha:** Windows Firewall may block UDP traffic on first use, so allow Max through the firewall prompt or the messages will silently drop.

## FAQ

### How does Max differ from Max for Live on Windows?

Max is the full standalone patching environment from Cycling '74. Max for Live is a runtime edition bundled with Ableton Live, and it can open patches but has restrictions on building standalones and using some external objects.

### Which audio driver should I choose in Audio Status?

Use ASIO when you have an ASIO driver from your interface vendor for lowest latency. WASAPI works without extra drivers, and DirectSound is a fallback for older hardware. MME is generally only for troubleshooting.

### Can I open patches made on macOS?

Yes. Max patches are cross-platform, though file paths inside `read` and `open` messages may need rewriting from POSIX to Windows style. Object behavior is otherwise the same.

### Where do third-party externals go on Windows?

Externals are installed into the Max 8 Packages folder or a project folder referenced by the patcher. Use File > Show Package Manager to install supported packages automatically.

## Notes

Max, MSP, and Jitter are trademarks of Cycling '74. Windows is a trademark of Microsoft Corporation. Version numbers, build behavior, and object sets may change between Max releases, so check the built-in reference for your installed version.

<!-- m:a3961c4195 -->
