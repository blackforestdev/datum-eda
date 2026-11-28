# DBV2 development library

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
