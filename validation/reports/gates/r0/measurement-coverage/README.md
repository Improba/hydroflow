# District and weir measurement coverage

R0, R-B2, 29 December 2026. Codex (GPT-6) inspected the publisher's laboratory
files offline, independently of the engine. The preceding [acquisition report](../measurements/README.md)
records the CC BY 4.0 licences, official records and archive integrity checks.
Both cases remain drafts.

## M02, Liège urban district

The [district inspection](district.json) lists the fields in every group, the
exceptions, archive and member digests, the ordered district coordinate pairs
and the rating-curve array dimensions. The two district HDF5 files have 23
and 19 experimental groups, respectively. All 42 have finite scalar inlet
flows QA/B/C, outlet depths h1/2/3, observed inlet depths hA/B/C, outlet flows
Q1/2/3 and shares QR1/2/3. Each QR equals 100 times its outlet flow divided
by the sum of the three outlet flows, to binary64 rounding precision. A
dimensionless share comparison therefore requires dividing the stored QR by
100. Keep depth errors in metres and share errors in their own unit.

Seven groups have scalar NaN placeholders for all three h_Q time series
and for the corresponding means and dispersions. Their outlet-flow and
outlet-share standard deviations are also missing, even though their outlet
flow and share means exist. The record identifies the exact groups. Across
both files the remaining 483 two-row signals have increasing timestamps.
Channel lengths differ and timestamp increments reach 0.55 in the file time
coordinate. A shared row index cannot serve as a synchronized time coordinate.
The observed h and Q means, the rating-curve reconstruction and any proposed
averaging window require distinct provenance.

The parameter files contain 26 paired district x/y coordinates and separate
rating-curve data for all three outlet channels. Boundary locations, polygon
connectivity, roughness conversion, the use of replicated groups, the
uncertainty of each target and independent metric review remain open.
[Li et al., district data](https://zenodo.org/records/5254164) ·
[Companion paper](https://www.nature.com/articles/s41597-022-01282-w)

## M03, VAMONOS weirs

**The low-Y edge of the survey is downstream.** The instrument travels from
downstream to upstream (data package description, section 2.3). Table 2
labels the downstream and upstream depths independently. For all 18 tests,
the published downstream number and the Y=0 header agree at the printed
precision. The arithmetic mean of the low-Y point means reproduces that
number. The mean of the high-Y point means reproduces the upstream number.
The numerical check permits the combined rounding of the 0.001 mm point
means and the 0.01 mm table. The membership of each edge row is identical
using 8, 10 or 12 mm from the observed extreme Y. The record includes all
2,272 points in its counts and identifies every processed result and geometry
PDF by exact archive path and SHA-256. [Weir inspection](weirs.json) ·
[Publisher's data package description, pp. 6 and 8](https://zenodo.org/records/5062775/files/Data_package_description.pdf)

The M03 draft prescribes the last measured row at the downstream boundary.
In acquisition order the last section is upstream. A candidate correction
could truncate the simulated domain at the low-Y survey section, prescribe
the reported downstream depth there after checking the local bed and datum,
and hold that section out of scoring. Retaining the physical outlet requires a
separate level-transfer justification. The geometry PDFs still need a reviewed
coordinate transform and crest mask for each geometry. Measurement uncertainty,
including the interpretation of Table 3, remains open. [VAMONOS deposit](https://zenodo.org/records/5062775)

## Offline replay

Use Python 3.11 or later with NumPy and h5py, plus Poppler pdftotext. Set
`archives` to a directory with the two original RARs and Processed_data.zip,
`description` to the deposited Data_package_description.pdf and `members` to
a directory for the four named HDF5 files. The archive and member SHA-256
checks run before HDF5 inspection. Extract only the required data members with
a RAR-capable libarchive reader. The commands below use its bsdtar interface.
The recorded inspection used libarchive's C reader and h5py 3.16.0.

```sh
mkdir -p "$members"
for name in ExpDistrict_Fr0_2.h5 ExpDistrict_Fr0_6.h5; do
    bsdtar -xOf "$archives/Dataset 1.rar" "Dataset 1/DistrictModel/$name" > "$members/$name"
done
for name in ModelGeometry.h5 RatingCurve.h5; do
    bsdtar -xOf "$archives/ModelsParameters.rar" "ModelsParameters/$name" > "$members/$name"
done

report=validation/reports/gates/r0/measurement-coverage
python3 -B "$report/verify.py" district "$archives" "$members" | diff -u "$report/district.json" -
python3 -B "$report/verify.py" weirs "$archives" "$description" | diff -u "$report/weirs.json" -
```

These records qualify source fields and section orientation. Setting case
parameters, adopting a boundary prescription, independent approval and
freezing acceptance criteria remain pending. No engine output was used.
