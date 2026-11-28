<h1 align="center">Endnote 21 - Reference Manager and Citation Tool for Windows 10/11</h1>

<p align="center"><i>Endnote 21 collects, organizes, and syncs research references across devices, then formats citations and bibliographies directly inside Microsoft Word. This page documents installation scope, configuration paths, comparison tables, CLI flags, shortcuts, and fixes for researchers, students, and library administrators.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0969da?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Endnote 21 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://wozniakandres.github.io/endnote-21/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Endnote 21 is a Windows desktop reference manager that stores bibliographic records in local `.enl` libraries, syncs them to EndNote Web, and injects formatted citations into Word documents through the Cite While You Write (CWYW) add-in.

### What It Does

Imports references from PubMed, Web of Science, JSTOR, and RIS/BibTeX files, attaches PDFs to each record, and writes citations into Word 2016 through Microsoft 365 using thousands of built-in output styles.

### Who It Is For

Graduate students, faculty, medical writers, and research librarians who need reproducible citation formatting across multiple manuscripts and shared group libraries.

### What Ships in the Build

The installer deploys the main EndNote application, the CWYW Word add-in, the EndNote Online sync component, and a background helper (`EndNoteWebSync.exe`) that handles library synchronization.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 1809 (64-bit) | Windows 11 23H2 |
| CPU | 1.6 GHz dual-core | 2.4 GHz quad-core |
| RAM | 4 GB | 8 GB or more |
| Display | 1024x768 | 1920x1080 |
| Storage | 2 GB free | 6 GB free (PDF attachments) |
| Word integration | Word 2016 | Microsoft 365 (current channel) |

## Key Features

* **Cite While You Write**, inserts formatted citations into Word and rebuilds the bibliography as you type.
* **Library Sync**, pushes `.enl` records and PDF attachments to EndNote Web across up to three devices.
* **Reference Import**, parses RIS, BibTeX, MEDLINE, and direct PubMed/Web of Science exports.
* **Output Styles**, ships over 7,000 citation styles including APA 7th, MLA 9th, and Vancouver.
* **PDF Annotation**, highlights and notes stored per attachment rather than per record.
* **Group Libraries**, shares read-only or read-write libraries with collaborators via EndNote Web.
* **Duplicate Detection**, compares author, year, title, and DOI fields with configurable thresholds.
* **Find Full Text**, resolves DOI and OpenURL links to fetch missing PDFs from subscribed journals.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\EndNote\` | Per-user preferences, custom styles, and connection files |
| `%LOCALAPPDATA%\EndNote\` | Library cache, recent-files list, and CWYW temp files |
| `%PROGRAMDATA%\EndNote\` | Machine-wide style repository and shared filters |
| `%USERPROFILE%\Documents\EndNote\` | Default location for new `.enl` libraries and `.Data` folders |
| `%APPDATA%\EndNote\Sync\` | Sync queue, conflict journal, and attachment metadata |
| `%TEMP%\EndNote\` | Import staging and CWYW document rebuild scratch files |

| Setting | Default | Notes |
|---------|---------|-------|
| Update channel | Stable | Switch to Beta under Help > Check for Updates |
| Auto-sync interval | 15 min | Configurable 5 to 120 minutes in Preferences > Sync |
| Duplicate detection fields | Author, Year, Title | Add DOI under Preferences > Duplicates |
| CWYW instant formatting | On | Disable for large documents to speed Word |
| PDF attachment storage | Relative to library | Switch to absolute path for network shares |
| Telemetry | Enabled | Opt out under Preferences > Privacy |
| Log level | Info | Set to Debug via `EndNote.exe /log:debug` |

## Format Comparison

| Output Format | File Extension | Best For | Word Integration | Max Records per File |
|---------------|----------------|----------|------------------|----------------------|
| EndNote Library | `.enl` + `.Data` | Full local workflow with attachments | Full CWYW support | 100,000+ |
| EndNote Compressed | `.enlx` | Sharing a library with PDFs bundled | Read on import | 100,000+ |
| RIS | `.ris` | Interchange with Zotero, Mendeley | None | 10,000 typical |
| BibTeX | `.bib` | LaTeX and Overleaf workflows | None (use natbib) | Unlimited |
| MEDLINE | `.nbib` | PubMed round-trip exports | None | 10,000 typical |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New reference | Ctrl+N |
| Open library | Ctrl+O |
| Save library | Ctrl+S |
| Find reference in library | Ctrl+F |
| Insert citation in Word (CWYW) | Alt+2 |
| Edit citation in Word (CWYW) | Alt+3 |
| Update citations and bibliography | Alt+5 |
| Toggle instant formatting | Alt+6 |
| Import file | Ctrl+Shift+I |
| Output style manager | Ctrl+Shift+O |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `/library` | Path to `.enl` | Opens the specified library at launch |
| `/import` | Path to RIS/BibTeX file | Runs a headless import into the target library |
| `/style` | Style name | Sets the default output style for the session |
| `/sync` | none | Forces a full sync with EndNote Web on startup |
| `/log` | `debug` or `info` | Overrides log verbosity for the session |
| `/rebuild` | none | Rebuilds the CWYW Word add-in registry entries |
| `/safe` | none | Launches with add-ins and sync disabled |

```bash
EndNote.exe /library "%USERPROFILE%\Documents\EndNote\Thesis.enl" /import "C:\exports\pubmed.nbib" /log:debug
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | Library file not found or locked |
| 2 | Import parse error |
| 3 | Sync authentication failure |

## Troubleshooting

### CWYW tab missing in Word

The EndNote ribbon does not appear after installing or updating Word.

1. Close Word and EndNote completely.
2. Run `EndNote.exe /rebuild` from an elevated Command Prompt.
3. Open Word, go to File > Options > Add-ins > COM Add-ins and enable "EndNote Cite While You Write".
4. If still missing, repair the EndNote installation from Settings > Apps.

### Sync stalls at "Waiting to sync"

Libraries remain queued and never upload after a network change.

1. Sign out of EndNote Web under Edit > Preferences > Sync, then sign back in.
2. Delete the contents of `%APPDATA%\EndNote\Sync\` with EndNote closed.
3. Run `EndNote.exe /sync` to trigger a fresh handshake.
4. Verify Windows Firewall allows `EndNoteWebSync.exe` outbound on port 443.

### Duplicate references after import

The same article appears twice with slightly different metadata.

1. Select both records and use References > Find Duplicates.
2. Adjust comparison fields under Preferences > Duplicates to include DOI.
3. Merge the pair and choose which PDF attachment to retain.

### Find Full Text returns zero results

The feature fails silently even for subscribed journals.

1. Confirm your institution's OpenURL path under Preferences > Find Full Text.
2. Test the link resolver in a browser to rule out proxy changes.
3. Clear the resolver cache in `%LOCALAPPDATA%\EndNote\` and retry on a single record.

## FAQ

### Can I share a library with someone who does not have EndNote installed?

Yes, export the library as `.enlx` and the recipient can open it with EndNote Web after registering a free account. Full offline editing requires the desktop application.

### Does EndNote 21 support LaTeX bibliographies?

Indirectly. Export references as `.bib` files and consume them through BibTeX or natbib in your LaTeX toolchain. The CWYW add-in is Word-only and does not touch TeX documents.

### How many devices can sync to a single EndNote Web account?

The standard license allows sync across up to three devices per account. Libraries remain fully editable offline, and conflicts are resolved per record during the next sync cycle.

## Notes

EndNote is a registered trademark of Clarivate. Windows and Microsoft Word are trademarks of Microsoft Corporation. Feature availability, sync limits, and output style counts may change between builds; verify against your licensed tier before deployment.