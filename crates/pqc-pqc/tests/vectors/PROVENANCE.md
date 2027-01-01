# NIST ACVP Test Vector Provenance

These fixtures are compact, reformatted extracts of the official NIST ACVP
`ML-KEM-keyGen-FIPS203` and `ML-KEM-encapDecap-FIPS203` internal projection
vectors for the `ML-KEM-768` parameter set, and the
`ML-DSA-keyGen-FIPS204`, `ML-DSA-sigGen-FIPS204`, and
`ML-DSA-sigVer-FIPS204` internal projection vectors for the `ML-DSA-65`
parameter set.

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

## ML-DSA-65 fixtures

- Source repository and commit: the same
  <https://github.com/usnistgov/ACVP-Server> commit
  `c719d09ba78c58c8a2083f0967c23fafb2e088bc` (2026-12-01).
- `ML-DSA-keyGen-FIPS204.json` derived from
  `gen-val/json-files/ML-DSA-keyGen-FIPS204/internalProjection.json`:
  `d4f2771fcb883f8cb77503b6e10416b0e2d4f7c20f5cd4998fa387a3b8ac9c8c`
  (882437 bytes).
- `ML-DSA-sigGen-FIPS204.json` derived from
  `gen-val/json-files/ML-DSA-sigGen-FIPS204/internalProjection.json`:
  `ba88872cab864233a00a440bd8702fc6592ab28c46f556d608c82e36a6b0d3b6`
  (8959562 bytes).
- `ML-DSA-sigVer-FIPS204.json` derived from
  `gen-val/json-files/ML-DSA-sigVer-FIPS204/internalProjection.json`:
  `4854f7925098fab1a5d934ad9d18c7173588257fded326749977630d5fe9173a`
  (4641144 bytes).
- Retrieved: 2026-12-31.

On 2026-12-31, the JSON files above were filtered to the `ML-DSA-65` pure
external test groups and reformatted from JSON into tab-separated text. Only
the fields below were retained; JSON structure, other parameter sets, and
non-selected test groups were removed. Hex strings are unchanged. The
resulting files are modified works derived from the NIST data, not the
original files.

| File | ACVP group | Rows | Bytes | SHA-256 |
| --- | --- | ---: | ---: | --- |
| `ml-dsa-65-keygen.tsv` | keyGen `tgId=2` (`AFT`) | 25 | 301026 | `28a2ff52ae2a5a580ed216119cdcff82f94bc1de07e21c7ffeb5a7de8490b508` |
| `ml-dsa-65-siggen-deterministic.tsv` | sigGen `tgId=3` (`AFT`, deterministic, pure external) | 15 | 400537 | `90deac1b76aef375de469e94afc4a2e74785ed4e59e0d4b02f620744606f403b` |
| `ml-dsa-65-siggen-randomized.tsv` | sigGen `tgId=15` (`AFT`, hedged/randomized, pure external) | 15 | 397081 | `a0132e7d97475ef9c6cba20840b801abf4e63b576b15f81b3f3ba4eb1f9fba2e` |
| `ml-dsa-65-sigver.tsv` | sigVer `tgId=3` (`AFT`, pure external) | 15 | 286135 | `444394efa9aa2ed6e15ab0939b558cd6113329d344726d13fe8bbf297853cd78` |

Column layouts are described by the `#` header lines at the top of each
file. The keyGen `hex_sk` column is the expanded signing key (4032 bytes);
deterministic and randomized sigGen use it only through a private test-only
decoder. `testPassed` and `reason` retain the ACVP expected outcomes.

## RFC 7748 and RFC 8032 fixtures

- **RFC 7748**, *Elliptic Curves for Security* (X25519 and X448), January 2016:
  <https://www.rfc-editor.org/rfc/rfc7748>.
  - Retrieved: 2027-01-01.
  - Source text SHA-256:
    `279ca0ecc5e92e2962e27b846986aeb74729d9dd34bd4a04a362f80dcb596ad3`.
  - Vectors used: Section 5.2 (X25519 scalar multiplication: the two
    single-call vectors and the iterated vectors for 1 and 1000 iterations)
    and Section 6.1 (X25519 Diffie-Hellman vector).
- **RFC 8032**, *Edwards-Curve Digital Signature Algorithm (EdDSA)*, January
  2017: <https://www.rfc-editor.org/rfc/rfc8032>.
  - Retrieved: 2027-01-01.
  - Source text SHA-256:
    `ed63657ff389301282b169b0abde9b5dd2c7e4d524fdfa5da6ff3094fc93c4c3`.
  - Vectors used: Section 7.1 pure Ed25519 test vectors 1, 2, 3, 1024, and
    SHA(abc).

On 2027-01-01, the vectors listed above were transcribed from the RFC text
into tab-separated rows. Hex strings were kept unchanged (lowercase as
published); comment/header lines describe the column layout and iteration
semantics. The resulting files are modified transcriptions of the RFC test
vectors.

| File | Source section(s) | Rows | Bytes | SHA-256 |
| --- | --- | ---: | ---: | --- |
| `rfc7748-x25519.tsv` | RFC 7748 Section 5.2 | 4 | 1071 | `e7236310f24dee70fbbcb47663d50a7ad89334a446ae5baafc48a0111ed810d6` |
| `rfc7748-x25519-dh.tsv` | RFC 7748 Section 6.1 | 1 | 470 | `54a99b9b58301eb0829623866ae500e6000cf2b9f3df8de278f57cb417be9af8` |
| `rfc8032-ed25519.tsv` | RFC 8032 Section 7.1 | 5 | 3621 | `f4669e896d83dc2ff8fe6fe7f70ee6b15bca131d3d97d3677dd9ae8b3a68a616` |

Column layouts are described by the `#` header lines at the top of each
file. The iterated X25519 rows are exercised by repeatedly applying
`X25519(k, u)` and updating `(k, u)` as specified in RFC 7748 Section 5.2;
the expected value is checked after the stated iteration count.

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
