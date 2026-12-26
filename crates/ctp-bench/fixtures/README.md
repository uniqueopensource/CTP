# Corpus provenance

Frozen on 26 December 2026. All gz files contain UTF8. Gzip is only used for distribution.

* metadata contains the first 70 package records returned by the Cargo metadata JSON API for the Linux build. Removed author fields and normalized local paths.
* logs contains actual Cargo resolver and build trace records from the CTP test build plus one captured Python JSON parsing exception at the end. The total is 10,000 lines. Excluded environment details, URLs, long identifiers and configuration output. This is a CI workload. Do not extrapolate to production server logs.
* html is the complete local rustdoc page for the Receipt structure, captured after cargo doc. Navigation, scripts and generated markup are included.
* rust concatenates all Rust sources under crates/ctp-core/src in path order at the first test run. typescript and python contain the two schema and metric check scripts at that time. Small files deliberately remain in the suite.
* table uses the public domain [OurAirports](https://ourairports.com/data/) airports.csv snapshot. Project ident, type, name, latitude, longitude and country. Query SQLite in ident order and take the first 2,000 rows with a CSV header. Coordinates are for testing only.
* privacy.tsv uses invented values and published test formats. The first column labels whether the line should have a detection. Precision and recall measure lines. They do not measure exact span coverage or establish a general false positive rate.

The measured interval covers Pack including classification setup for an explicit content type, block hashing, estimated counts and unsigned receipt construction. The timer excludes exact BPE counting, decompression, engine creation, restoration and persistent storage. Each workload has one warmup. Every measured result is restored and compared. Peak memory is the cumulative Linux process high water mark including token tables. Other systems report null. Percentiles use nearest rank.
