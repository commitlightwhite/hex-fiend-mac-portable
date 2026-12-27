<h1 align="center">HEX Fiend Mac Portable - Windows Hex Editor and Binary Diff Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2ea44f?style=flat" alt="Release v1.0"></p>

<p align="center"><i>HEX Fiend Mac Portable - hex editor, binary diff, byte level editing, Windows utility</i></p>

<p align="center"><img src="./assets/cover.png" alt="HEX Fiend Mac Portable on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://commitlightwhite.github.io/hex-fiend-mac-portable/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A firmware maintenance engineer who has used HEX Fiend Mac Portable for about two years, mostly for patching configuration blobs, comparing ROM dumps, and hand editing small binary records pulled off embedded devices.
​
## Opening question

> Q: What does a normal day with HEX Fiend Mac Portable look like for you?

Most mornings start with a dump opened straight from the file dialog. The template view is what keeps me in the tool: I can see typed fields over the raw bytes instead of guessing offsets. Then I patch a few values, save, and move on. It stays open all day.

## On the workflow
​
> Q: How do you get a project started in HEX Fiend Mac Portable?

> I open the binary and immediately switch to the hex view with the offset column pinned. Before touching anything, I run a search on a known magic string using the search panel, so I know where the header really ends. That takes a minute and saves an hour of scrolling.

> Q: What happens in the middle of a long editing session?

> The middle is all about the binary diff. I save a copy, make changes in the other pane, and let the diff highlight every differing byte. The range selection and insert/delete commands handle length changes without wrecking alignment. I also keep the undo history open, because a bad edit is obvious at the byte level.

> Q: How do you finish and hand work off?

> I compare the final file against the original once more, then export the diff as a patch or just copy the changed ranges into the ticket. The checksum view gets a quick look before I sign off. The file leaves my machine as a plain binary, so nothing else is needed.
​
## Hot takes

| Topic | Hot take |
| --- | --- |
| Templates | worth learning early |
| Diff view | the real reason to open it |
| Undo history | best kept at defaults |
| Checksums | underrated and quick |
| Offset view | pin it and forget it |

## Closing question

> Q: What would you tell someone starting with HEX Fiend Mac Portable today?

> Set the default view to hex with offsets pinned on day one, and save a copy before any edit. That habit alone means every mistake is recoverable. Then learn the diff tool early, because it turns guesswork into a two pane comparison.

## Notes

HEX Fiend Mac Portable is an independent packaging effort; Hex Fiend is a separate project and its name and marks belong to its respective owners. This page is not affiliated with or endorsed by them. Behaviour may differ between builds and Windows versions.

<!-- m:6c88aa585e -->

