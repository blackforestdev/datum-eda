# DBV2 development library

## Open the sealed footprint workspace

The sealed development database has 13,840 selectable native footprints,
13,840 packages and 282,592 padstacks at generation 1. It includes development
source records. The engine verified all 13,840 distinct footprint UUIDs by paging
the ordinary picker search. The two MouseBite jumpers and SW_SPST_PTS647_Sx70
are absent from this source catalog. The original-source capture target of 15,001
remains open.

Restore the workspace to a fresh file from a checkout. In Datum’s Library Browser,
open the resulting database. The normal default for a dedicated development user
is its XDG data directory followed by `datum-eda/library/library.sqlite`.
Restore refuses to overwrite an existing library. Use the host’s configured
library resource policy for search and placement.

```sh
python3 scripts/library_archive.py restore library/development/sealed-footprints ./footprint-workspace.sqlite
```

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
