<h1 align="center">Minitool Shadowmaker Business - Networked Windows Backup and Imaging on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7c3aed?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Minitool Shadowmaker Business - Windows backup software, scheduled imaging, remote deployment, small team IT</i></p>

<p align="center"><img src="./assets/cover.png" alt="Minitool Shadowmaker Business on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Setup Assistant</h2>
​
<p align="center">
  <a href="https://ilham1986.github.io/minitool-shadowmaker-business/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

The user is a sysadmin for a 40-seat engineering firm, three years on Minitool Shadowmaker Business. The user handles workstation images, monthly full backups, and restoring machines after failed updates, all from one console on the office LAN.

## Opening question

> Q: What does a normal day of backups look like for you?

The user checks the console first thing, confirms last night's scheduled jobs finished, and reads the failure log. Most days it is quiet. The real work starts when a laptop dies: the user opens the backup list, picks the most recent image, and restores to bare metal before lunch.

## On the workflow

> Q: How do you start a new backup job?

The user opens the Backup module, chooses Disk Backup rather than system only, and points it at the OS drive plus the data partition. The user sets the schedule to weekly full with daily incrementals, then saves the task. One template covers most machines.

> Q: What happens mid session when a job misbehaves?

The user watches active tasks in the Manage tab and checks the log if a job stalls. Nine times out of ten it is a machine that went to sleep, so the user fixes the power policy and reruns. For stubborn targets, the user switches to the remote deployment console and pushes the job again.

> Q: How do you wrap up and hand things off?

The user does a test restore of one image to a spare drive every month, which is the only proof that matters. Then the user exports the task list and keeps it with the recovery media. When a new machine arrives, the user clones the baseline image straight from the console.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Incremental backups | best kept at defaults |
| Remote deployment | worth learning early |
| Full image restores | test them monthly, not yearly |
| Backup encryption | set once, then forget it |
| Scheduling | weekly full, daily incremental, nothing fancier |

## Closing question
​
> Q: What would you tell someone starting with Minitool Shadowmaker Business today?

Set a weekly full and daily incremental schedule on day one, and never skip the recovery media creation. The user has seen too many teams with perfect backups and no way to boot them. Build the media first, back up second, and test a restore within the first month.
​
## Notes

Minitool Shadowmaker Business is a product of MiniTool Software Limited. Windows is a trademark of Microsoft Corporation. This page is an independent write-up and is not affiliated with or endorsed by either company.

<!-- m:b6256c6bae -->
