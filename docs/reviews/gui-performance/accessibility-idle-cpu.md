# Accessibility worker consumes a full CPU at idle

QA issue `dat-atspi-idle-spin-o97i`, 2026-11-20.

## Diagnosis

On the eight-logical-CPU QA host, the `datum-atspi` thread in the release GUI used 99.0%, 99.9%, and 99.9% of one CPU in consecutive one-second samples. The main GUI thread slept. The accessibility worker eventually accumulated 20 minutes 35 seconds of CPU time.

Four consecutive system calls from the worker returned the same result. The first descriptor was its wake socket. The second descriptor was disabled because the worker had no accessibility-bus connection.

```text
poll([{fd=49, events=POLLIN, revents=POLLIN}, {fd=-1, events=POLLIN, revents=0}], 2, -1) = 1
```

The worker consumed a pending update and entered the disconnected wait with a wake byte still queued. Each poll reported the same byte. Both disconnected paths skipped the read that clears the notification, allowing the worker to spin indefinitely. The running process had discarded the error that originally caused the disconnection.

## Reproduction and correction

Launch the release GUI with a fresh home and private headless Weston display. Set `AT_SPI_BUS_ADDRESS` to a nonexistent Unix socket and leave the GUI idle. Sample user and system CPU ticks in the `datum-atspi` task over three wall-clock seconds. As a connected control, launch with a private session bus and accessibility registry and query the Datum root's children.

The correction drains readable wake notifications in the common wait function before the next pending update is taken. A publisher stores the update under the mutex before writing its wake byte. The next iteration therefore sees queued updates even when several notifications are drained together. A bus-only wake still dispatches accessibility requests, and a closed publisher still ends the worker.

## Release GUI verification

Each sample covers three seconds without input following window startup. CPU seconds are the change in Linux task or process user and system ticks. A reading of 0.00 means the counter did not advance during the sample.

| Release | Accessibility bus | Worker CPU seconds | GUI process CPU seconds |
| --- | --- | ---: | ---: |
| Before fix | Unavailable | 2.98 | 3.32 |
| Corrected | Unavailable | 0.00 | 0.01 |
| Before fix | Connected | 0.00 | 0.29 |
| Corrected | Connected | 0.00 | 0.15 |

The corrected worker was asleep in `do_sys_poll` at the end of both samples. On the connected bus, the test matched the registry entry to the GUI process ID and the Datum accessibility root returned its main window to a client's `GetChildren` request. The first connected candidate run also returned the window and recorded zero worker ticks, then hit a private portal unmount race during harness cleanup. The reported connected sample waited for that unmount and exited successfully.

The measured release executable had SHA-256 `3afe5ab8c7a8cd2ed3851228ee827e6a87618ca98a3b556dfba9342dbc994859`. It was built in the shared worktree during concurrent component-picker development. These observations cover the accessibility fix.

Independent review verified the binary digest, measurement method, connected client response and wake ordering. A separate isolated launch of that binary with the bus unavailable also measured 0.00 worker CPU seconds over 3.0001 seconds and found the worker asleep in `do_sys_poll`.

Five focused release-mode Rust tests passed, including the regression that checks a multi-buffer wake backlog, a subsequent notification, and publisher closure. The unit suite skips its opt-in live-bus test by default. The connected GUI run above exercised registration and a client query through the private registry.
