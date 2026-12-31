# Security policy

EH3D-ROUTEPRO reads files that other people may send: HP-GL `.PLT` plot files, the tool table and the machine configuration. The readers are written not to panic on malformed input; a command they do not understand is counted and ignored, not guessed.

**Start can move a real machine.** With `connection = rs232`, `usb` or `node` in the machine file the program drives the router itself (axes and spindle); with `server` it sends the job to the EH3D server, which drives it. Without a machine file, and with `connection = demo`, everything runs on the built-in simulator.

What this program does **not** do: it is not a safety system and it is no substitute for the machine's own power switch and emergency stop. `Esc` and the fault line of the control unit stop a job by software, which needs the computer, the program and the link to be working. Keep a hand on the power switch, and try a job with the spindle off first.

## Reporting a problem

Please report a vulnerability privately to **electrohobby3d@gmail.com**, with the file or the steps that show it. Do not open a public issue for it. You will get an answer as soon as possible; this is a one-person project.
