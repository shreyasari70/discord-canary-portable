<h1 align="center">Discord Canary Portable - Self-Contained Experimental Chat Client for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-166534?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Discord Canary Portable - portable chat client, local profiles, no installer, Windows 10/11</i></p>

<p align="center"><img src="./assets/cover.png" alt="Discord Canary Portable on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Open the Setup Guide</h2>

<p align="center">
  <a href="https://shreyasari70.github.io/discord-canary-portable/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A community moderator and server admin who has run Discord Canary Portable for about two years, mostly to test early client builds against their community's bots and overlays without disturbing the stable install on the same machine.
​
## Opening question

> Q: What does a normal day with Discord Canary Portable look like for you?

I keep it on a USB stick and launch it from there. The profile lives in the app folder, so my settings and logins travel with it. I spend most mornings in voice channels checking how a new Canary build handles screen share before I tell the server it is safe to update.

## On the workflow

> Q: How do you start a session?

I open the launcher from the portable folder and point it at the local profile. The first thing I check is the Developer Settings panel, confirming the canary update channel is set to what I expect. That takes ten seconds and saves me from chasing a bug that was already fixed.

> Q: What happens in the middle of a working session?

Voice and screen share get tested side by side. I watch the Overlay toggle while sharing a game feed, then flip between two accounts using the account switcher to see if the new build breaks anything. If something misbehaves, I copy the logs straight from the profile folder.

> Q: How do you wrap up and hand things off?

I close the client cleanly so the local profile database is flushed, then zip the profile folder and drop it in our shared drive. Teammates can drop that zip into their own copy and pick up the exact settings I tested. No export dialog needed.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Canary channel | worth it if you actually test |
| Overlay | leave it off until you need it |
| Profile folder | back it up before every update |
| Voice settings | best kept at defaults |
| Account switcher | worth learning early |

## Closing question

> Q: What would you tell someone starting with Discord Canary Portable today?

Keep the whole thing in one folder and back that folder up before you touch an update. Once the profile sits next to the executable, rollback is just a copy and paste, and you stop fearing the experimental channel.

## Notes

Discord and Discord Canary are trademarks of Discord Inc. Discord Canary Portable is an independent packaging of the Canary desktop build and is not affiliated with or endorsed by Discord Inc. Build behavior reflects the upstream Canary channel at the time of packaging.

<!-- m:cdd98b4143 -->
