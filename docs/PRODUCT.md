# Product definition

## Problem

Single-monitor users watching livestreams while gaming must switch applications to read or send chat messages.

## Vision

Interact with livestreams without interrupting gameplay, independently of streaming provider.

## MVP requirements

- Connect to Twitch as the user, with one active channel at a time.
- Activate microphone recording using a configurable global shortcut.
- Transcribe speech, display a preview, and require explicit approval before sending; support cancellation.
- Provide an independent chat overlay with configurable visibility, position, opacity and font size.
- Support click-through mode and visible recording and connection states.
- Provide selectable local and cloud speech recognition; implement local first, then a cloud provider.
- Target Arch Linux for the MVP and validate windowed or borderless gameplay early. Follow with Windows compatibility testing and optimization.

## Non-goals for MVP

Multiple simultaneous channels, additional streaming providers, graphics injection, guaranteed exclusive-fullscreen support, and simultaneous multi-OS development.

## Acceptance criteria

A user can read chat, record a message, review it and send it to the selected channel without switching away from a supported game. Cancellation never sends a message. Failures are visible and recoverable. Cloud audio transmission is disclosed before use.
