<h1 align="center">Sdrangel - SDR demodulation and spectrum analysis suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-7c3aed?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><i>Sdrangel - SDR demodulator, spectrum analyzer, digital modes, RTL-SDR</i></p>

<p align="center"><img src="./assets/cover.png" alt="Sdrangel on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows 10/11 Download</h2>

<p align="center">
  <a href="https://arifrastogi1770.github.io/sdrangel/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Sdrangel

Sdrangel is an open-source software-defined radio application from the f4exb project. It demodulates and analyzes live RF signals across many digital modes, with support for a wide range of SDR hardware on Windows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core x86-64 | Quad-core with AVX2 |
| RAM | 4 GB | 8 GB or more |
| GPU | OpenGL 3.3 capable | Discrete GPU with OpenGL 4.5 |
| Storage | 500 MB free | 2 GB free for recordings |
| SDR hardware | One supported device (RTL-SDR, Airspy, HackRF) | Multiple devices for simultaneous channels |

## Recipes

### Recipe 1: Decode a local FM broadcast station

Tune and demodulate an analog FM station to confirm your SDR is working.

1. Plug in your SDR, open Sdrangel, and select it from the **Sampling devices** list in the main window.
2. Set the center frequency in the device panel to a known local FM frequency, for example 100000000 Hz.
3. Add a **NFM demodulator** channel and set its input frequency offset to zero.
4. Set the demodulator bandwidth to 12500 Hz and enable audio output.

**Gotcha:** RTL-SDR sticks drift slightly, so nudge the offset by a few kHz if audio sounds distorted.

### Recipe 2: Capture an IQ recording for later analysis

Save raw radio samples so you can replay a signal without the hardware attached.

1. Open the device panel and set your center frequency and sample rate.
2. Click the **Record** button in the device toolbar and choose a `.wav` or `.sdriq` output file.
3. Let it run for the desired duration, then click **Record** again to stop.
4. To replay, select **File input** as the sampling device and load the saved file.

**Gotcha:** Large sample rates fill disks fast, so a 2 MS/s capture consumes roughly 16 MB per second.
​
### Recipe 3: Decode APT weather satellite images

Receive and decode NOAA APT images from a passing satellite.

1. Tune to 137.100 MHz (NOAA 19) using a VFO or the device center frequency.
2. Add an **NFM demodulator** with a bandwidth of about 40000 Hz.
3. Set the audio output to a `.wav` file and start recording before the pass begins.
4. Process the recording in an APT decoder such as WXtoImg or SatDump.

**Gotcha:** APT needs a circularly polarized antenna and a clear sky view, so a whip indoors usually yields noise.

### Recipe 4: Monitor a DMR repeater with the channel analyzer

Identify talkgroups and slots on a local DMR signal.

1. Tune to the repeater frequency and add a **DMR demodulator** channel.
2. Set the color code and timeslot filtering if you know them, otherwise leave them open.
3. Enable the **Channel analyzer** panel to see the symbol constellation and slot activity.
4. Route decoded audio to your speakers or a vocoder decoder.

**Gotcha:** DMR audio requires a vocoder plugin such as mbelib or Codec2, and raw output without one sounds like noise.

### Recipe 5: Scan a band for active frequencies

Sweep a range and log where signals appear.

1. Select your SDR device and open its **Frequency scanner** plugin.
2. Define a scan range in the scanner settings, for example 144 MHz to 148 MHz.
3. Set the step size to match your band plan, such as 12.5 kHz.
4. Start the scan and watch the results table for peak frequencies.

**Gotcha:** A fast scan step can miss short transmissions, so slow the dwell time for bursty signals.

### Recipe 6: Decode ADS-B aircraft positions

Track nearby aircraft by demodulating 1090 MHz Mode S.
​
1. Tune the device to 1090000000 Hz with at least a 2 MS/s sample rate.
2. Add the **ADS-B demodulator** channel and enable it.
3. Open the **ADS-B** table view to see callsigns, altitudes, and positions.
4. Optionally forward decoded frames to a map overlay for visual tracking.
​
**Gotcha:** The 1090 MHz signal is weak and short, so use a dedicated 1090 MHz antenna and short coax run.

## FAQ
​
### Can Sdrangel run multiple demodulators at once?

Yes. Add multiple channel plugins to a single device, each with its own frequency offset, as long as the total span fits within the device sample rate.

### Which SDR devices work with Sdrangel on Windows?

RTL-SDR, Airspy, HackRF, LimeSDR, SDRplay, and several others are supported through built-in or plugin device interfaces. Check the device list in the sampling device dialog for the exact set.

### Does Sdrangel support recording and replaying IQ data?

Yes. Use the record button in the device panel to capture to a file, then select the file input device to replay the samples later for offline analysis.

### How do I decode digital voice modes like DMR or D-Star?

Add the corresponding demodulator channel and supply a vocoder plugin such as mbelib or Codec2. Without a vocoder the decoded bitstream will not produce intelligible audio.

## Notes

Sdrangel is developed by the f4exb open-source project. SDR hardware names such as RTL-SDR, Airspy, HackRF, and LimeSDR are trademarks of their respective owners. Windows is a trademark of Microsoft Corporation.

<!-- m:9f5c4cbc6b -->
