# ML-KEM-768 NIST ACVP Test Vector Provenance

These fixtures are compact, reformatted extracts of the official NIST ACVP
`ML-KEM-keyGen-FIPS203` and `ML-KEM-encapDecap-FIPS203` internal projection
vectors for the `ML-KEM-768` parameter set.

## Source

- Repository: <https://github.com/usnistgov/ACVP-Server>
- Commit: `c719d09ba78c58c8a2083f0967c23fafb2e088bc` (2026-12-01)
- `keygen.json` source:
  `gen-val/json-files/ML-KEM-keyGen-FIPS203/internalProjection.json`
  at commit `c719d09ba78c58c8a2083f0967c23fafb2e088bc`
- `encapdecap.json` source:
  `gen-val/json-files/ML-KEM-encapDecap-FIPS203/internalProjection.json`
  at commit `c719d09ba78c58c8a2083f0967c23fafb2e088bc`
- Retrieved: 2026-12-31
- Original SHA-256 and lengths:
  - `keygen.json`: `1708c2d54d17a53577cd56694c002ef7a6687baaf05d567a077fee770a56d713`
    (558841 bytes)
  - `encapdecap.json`: `42d4cf0816c9998fd43259ffd28773944be096a94dff2140346fa3f6de75f055`
    (1466549 bytes)

## Changes made for this repository

On 2026-12-31, the two JSON files above were filtered to the `ML-KEM-768`
test groups and reformatted from JSON into tab-separated text. Only the test
fields below were retained; JSON structure and other parameter sets were
removed. Hex strings are unchanged. The resulting files are modified works
derived from the NIST data, not the original files.

| File | ACVP group | Rows | Bytes | SHA-256 |
| --- | --- | ---: | ---: | --- |
| `ml-kem-768-keygen.tsv` | keyGen `tgId=2` (`AFT`) | 25 | 182661 | `765c735254e0253c1ade78ba20d6530a7064ef425433cd85c4cec48bf31a53db` |
| `ml-kem-768-encapsulation.tsv` | encapDecap `tgId=2` (`encapsulation`, `AFT`) | 25 | 237099 | `fbb91b4b4b172f42c9da7c2bea6e39135f1ac967496009f77503925b8bc4c7cb` |
| `ml-kem-768-decapsulation.tsv` | encapDecap `tgId=5` (`decapsulation`, `AFT`) | 10 | 94520 | `1b1b936837df64fc33f33fc92ace99fef2be4720552b9e6e1f88e21441efd15b` |
| `ml-kem-768-decapsulation-key-check.tsv` | encapDecap `tgId=9` (`decapsulationKeyCheck`) | 10 | 72085 | `74dfea2d2bbf96bb7aa6f734b89d3584474a6b06021a69e6099f31a10265ea9d` |
| `ml-kem-768-encapsulation-key-check.tsv` | encapDecap `tgId=10` (`encapsulationKeyCheck`) | 10 | 72216 | `edae03cdcf816b9e38b5725bac67691d2260cd2906c1f8f3be8d645cb41fa897` |

Column layouts are described by the `#` header lines at the top of each
file. `testPassed` and `reason` retain the ACVP expected outcomes.

## Notice

This repository's extracted fixtures are derived from NIST-developed software.
The following notice is retained from the source repository:

> NIST-developed software is provided by NIST as a public service. You may use,
> copy, and distribute copies of the software in any medium, provided that you
> keep intact this entire notice. You may improve, modify, and create
> derivative works of the software or any portion of the software, and you may
> copy and distribute such modifications or works. Modified works should carry
> a notice stating that you changed the software and should note the date and
> nature of any such change. Please explicitly acknowledge the National
> Institute of Standards and Technology as the source of the software.
>
> NIST-developed software is expressly provided "AS IS." NIST MAKES NO
> WARRANTY OF ANY KIND, EXPRESS, IMPLIED, IN FACT, OR ARISING BY OPERATION OF
> LAW, INCLUDING, WITHOUT LIMITATION, THE IMPLIED WARRANTY OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE, NON-INFRINGEMENT, AND DATA ACCURACY. NIST
> NEITHER REPRESENTS NOR WARRANTS THAT THE OPERATION OF THE SOFTWARE WILL BE
> UNINTERRUPTED OR ERROR-FREE, OR THAT ANY DEFECTS WILL BE CORRECTED. NIST
> DOES NOT WARRANT OR MAKE ANY REPRESENTATIONS REGARDING THE USE OF THE
> SOFTWARE OR THE RESULTS THEREOF, INCLUDING BUT NOT LIMITED TO THE
> CORRECTNESS, ACCURACY, RELIABILITY, OR USEFULNESS OF THE SOFTWARE.
>
> You are solely responsible for determining the appropriateness of using and
> distributing the software and you assume all risks associated with its use,
> including but not limited to the risks and costs of program errors,
> compliance with applicable laws, damage to or loss of data, programs or
> equipment, and the unavailability or interruption of operation. This
> software is not intended to be used in any situation where a failure could
> cause risk of injury or damage to property. The software developed by NIST
> employees is not subject to copyright protection within the United States.
