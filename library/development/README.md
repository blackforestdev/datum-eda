# DBV2 development library

## Install the designer workspace

The integrated DBV2 workspace contains 13,840 selectable footprints, 17,527
symbols and 17,527 units. Its history retains two retired MouseBite jumper
footprints. Including retired heads, the database holds 13,842 footprints,
13,842 packages and 282,596 padstacks. The source conversion still falls short
of the original 15,001-footprint capture target. SW_SPST_PTS647_Sx70 is absent.

Install into a fresh development data home, then launch Datum using that same
absolute XDG_DATA_HOME and the host's configured library resource policy.

```sh
export XDG_DATA_HOME="$HOME/.local/share/datum-development"
python3 scripts/library_archive.py install-development "$XDG_DATA_HOME"
```

Datum's Library Browser opens the installed
`datum-eda/library/library.sqlite` in this data home. Installation refuses to
overwrite an existing library. To restore into a separately named file, run

```sh
python3 scripts/library_archive.py restore library/development/designer-workspace ./designer-workspace.sqlite
```

The designer archive contains 114 compressed parts encoding changed pages and
references to the standalone `sealed-footprints` archive. Keep both directories
together. Restore needs about 7.36 GB of disk space on the destination filesystem
during reconstruction. The manifest pins the SHA-256 of each delta part, the
base database and the final database. The standalone base preserves the sealed
footprint import at generation 1.

This development workspace retains original source bytes, conversion records and
its transaction history, including import requests with workstation-local paths.
The symbols and units come from Datum's tracked KiCad symbol bundle, version
9.0.8-1~bpo13+1. Its [copyright notice, CC BY-SA 4.0 license and electronic-design
exception](../../crates/engine/assets/library/kicad/COPYRIGHT.txt) accompany
the source data. The production install command uses the separately published
release archive.

## Original conversion inventory

The source inventory preserves the converted native footprint, package and padstack
payloads and their source records from the KiCad 9.0.8 footprint corpus. The
inventory contains 13,840 staged footprints, 13,840 packages and 282,592 padstacks.
The migration ledger records a cause for each of the other 1,576 input files.
This snapshot precedes sealing and has zero selected workspace heads.

Restore the SQLite file into a fresh destination from the checkout root:

```sh
python3 scripts/library_archive.py restore library/development/source-inventory ./source-inventory.sqlite
```

The manifest pins the SHA-256 of the reconstructed database. All parts are
ordinary Git blobs. The restored database contains the original source bytes
and Datum's converted data. KiCad's footprint copyright, license and exception
are in [KiCad-footprints-COPYRIGHT.txt](KiCad-footprints-COPYRIGHT.txt).
