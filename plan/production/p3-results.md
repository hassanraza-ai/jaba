# P3 · Native performance data

[Decision and limitations](03-performance.md) · [Build identities and P1 results](p3-method.md) · [Reproduction](../../benchmarks/README.md#p3-paired-measurements)

## Raw measurements

| Target | First campaign | Second campaign | Callgrind and Memcheck |
| --- | --- | --- | --- |
| Ubuntu Lite | [Timings and RSS](p3/lite-1.json) | [Timings and RSS](p3/lite-2.json) | [Profiles](p3/lite-profile.json) |
| Ubuntu Complete | [Timings and RSS](p3/complete-1.json) | [Timings and RSS](p3/complete-2.json) | [Profiles](p3/complete-profile.json) |

[Slot counts](p3/slots.json) · [Process restart and resident memory samples](p3/replay.json) · [Same CPU timings](p3/affinity.json) · [Startup and 1,000 responses](p3/residency.json) · [Table generator](../../benchmarks/p3_report.py)

## How to read the tables

All arrows run from P2 to the candidate. Each timing cell gives median, nearest-rank 95th percentile and interquartile range with linear interpolation. A negative change means a lower median elapsed time. Throughput is completed operations divided by total measured seconds on that side. Raw times use nanoseconds.

* **Build and launch** cover 30 alternating pairs per run after two warmups. Check runs `wagora`. Compile and link are standalone object and link probes. In particular, Zig can satisfy the object probe from its cache. Build runs a normal one-shot `jor kra --release` with a fresh output, including inventory checks. Do not add the probes to the build time. Startup launches the program, exchanges one zero request and exits.
* **Runtime** covers 300 alternating requests per case after six warmups. Each request includes the pipe round trip. Integer computes 10,000 checked iterations, text counts Unicode scalars, array appends 1,024 elements, reverses them and computes a weighted sum, parse reads 2,048 scores, tasks joins four computations, school reports on 256 pupils and digits converts 1,000 digits to Pashto. Roster is a separate process with a complete edit, rollback and report transcript, measured 30 times. The P6 applications still need their own journeys when they are available.
* **Memory and profiles** use fresh processes. RSS shows the median of 30 GNU time peak readings with the maximum in parentheses. Counts are for one diagnostic process per side under each tool, outside the timed samples. Each process runs ten identical requests or one roster session. Allocations and bytes are cumulative system allocator traffic. All 32 Memcheck runs reported zero errors and zero definitely, indirectly or possibly lost bytes. Each retained 9,216 reachable bytes in two blocks at exit.
* **Fresh pairs** pool six independent launches of each persistent program, with 100 checked responses per case per launch. Check and startup each pool six groups of 30 fresh launches. The final column counts groups where the candidate median was lower.
* **Resident pages** show median KiB from 30 Linux `smaps` readings per case after ten answers with the process still running. Program, other files and anonymous mappings divide the resident set by mapping pathname. Private dirty and proportional set size (PSS) are separate views of the same pages. These snapshots measure a different moment from GNU time's lifetime peak.
* **Same CPU controls** pin the caller and both programs to one logical CPU, rotating across 0, 1, 2 and 3. Each CPU contributes 300 responses per single-thread case after six warmups and 100 startups per side after four warmups. The last column reports median changes in CPU order. Each row pools the samples for the first three columns. The four-task case keeps its original four-CPU setting and is omitted here.

## Measurements

### Lite run 1

| Case | Unit | Before median / p95 / IQR | After median / p95 / IQR | Median change | Per second |
| --- | --- | --- | --- | --- | --- |
| check | ms | 3.09 / 4.65 / 0.92 | 3.01 / 4.03 / 0.44 | -2.6% | 302.7 → 320.4 |
| compile | ms | 563.03 / 760.24 / 131.75 | 554.17 / 760.51 / 84.61 | -1.6% | 1.7 → 1.7 |
| link | ms | 617.57 / 862.22 / 114.88 | 563.40 / 711.20 / 74.54 | -8.8% | 1.6 → 1.7 |
| build | ms | 1239.28 / 1469.39 / 179.99 | 1241.97 / 1643.77 / 212.07 | +0.2% | 0.8 → 0.8 |
| startup | ms | 2.29 / 4.74 / 0.88 | 2.89 / 4.17 / 1.19 | +26.3% | 382.5 → 354.1 |
| roster | ms | 36.65 / 53.43 / 6.38 | 36.47 / 55.97 / 13.33 | -0.5% | 25.8 → 25.4 |
| integer | µs | 116.15 / 181.41 / 56.60 | 88.29 / 167.08 / 39.14 | -24.0% | 8,092.5 → 9,511.7 |
| text | µs | 55.83 / 99.73 / 19.77 | 54.60 / 108.87 / 21.96 | -2.2% | 15,797.4 → 15,358.5 |
| array | µs | 158.10 / 229.92 / 49.33 | 114.03 / 222.97 / 44.67 | -27.9% | 6,100.1 → 7,484.1 |
| parse | µs | 524.39 / 699.11 / 74.05 | 514.56 / 802.99 / 81.76 | -1.9% | 1,766.6 → 1,800.1 |
| tasks | µs | 719.22 / 1269.43 / 189.51 | 627.35 / 1461.52 / 171.86 | -12.8% | 1,201.6 → 1,288.3 |
| school | µs | 437.19 / 636.46 / 69.21 | 412.07 / 681.31 / 87.69 | -5.7% | 2,037.0 → 2,119.5 |
| digits | µs | 60.49 / 104.68 / 26.30 | 58.51 / 145.02 / 24.28 | -3.3% | 8,649.1 → 11,263.2 |

### Lite run 2

| Case | Unit | Before median / p95 / IQR | After median / p95 / IQR | Median change | Per second |
| --- | --- | --- | --- | --- | --- |
| check | ms | 3.63 / 5.54 / 1.64 | 3.28 / 8.11 / 0.93 | -9.8% | 263.7 → 250.9 |
| compile | ms | 573.61 / 753.36 / 81.00 | 583.98 / 799.98 / 109.79 | +1.8% | 1.7 → 1.6 |
| link | ms | 589.95 / 777.15 / 110.87 | 590.57 / 837.16 / 170.85 | +0.1% | 1.6 → 1.6 |
| build | ms | 1332.48 / 1517.07 / 252.19 | 1261.15 / 1633.01 / 232.52 | -5.4% | 0.8 → 0.8 |
| startup | ms | 2.81 / 3.73 / 0.94 | 2.95 / 4.44 / 1.18 | +4.8% | 367.9 → 344.9 |
| roster | ms | 41.57 / 60.22 / 10.41 | 38.07 / 50.79 / 7.90 | -8.4% | 23.4 → 25.2 |
| integer | µs | 79.53 / 150.87 / 45.95 | 102.42 / 176.05 / 49.75 | +28.8% | 11,023.4 → 8,672.8 |
| text | µs | 44.08 / 88.89 / 23.11 | 60.29 / 132.89 / 28.57 | +36.8% | 20,375.1 → 13,838.1 |
| array | µs | 128.41 / 218.10 / 44.22 | 132.72 / 232.18 / 47.46 | +3.4% | 7,171.5 → 6,987.6 |
| parse | µs | 509.57 / 703.47 / 96.44 | 537.00 / 776.91 / 86.56 | +5.4% | 1,881.9 → 1,747.6 |
| tasks | µs | 670.66 / 1724.65 / 232.46 | 698.92 / 1266.58 / 194.19 | +4.2% | 1,155.9 → 1,153.0 |
| school | µs | 409.28 / 768.70 / 93.93 | 430.78 / 620.10 / 73.02 | +5.3% | 2,164.0 → 2,095.4 |
| digits | µs | 47.25 / 108.79 / 27.53 | 66.40 / 137.07 / 28.02 | +40.5% | 15,990.4 → 12,648.7 |

### Lite resources

| Case | Peak RSS KiB, run 1 | Peak RSS KiB, run 2 | Instructions | Allocations | Allocated bytes |
| --- | --- | --- | --- | --- | --- |
| integer | 4768 (4956) → 4782 (4960) | 4824 (4960) → 4806 (5016) | 9,707,826 → 9,707,812 | 151 → 151 | 38,352 → 38,352 |
| text | 4956 (5088) → 4948 (5072) | 4960 (5084) → 4958 (5088) | 3,058,739 → 3,058,725 | 150 → 150 | 283,207 → 283,207 |
| array | 4950 (5064) → 4926 (5084) | 4940 (5088) → 4944 (5084) | 12,110,111 → 9,724,227 | 273 → 273 | 1,025,552 → 1,025,552 |
| parse | 5086 (5212) → 5084 (5216) | 5068 (5220) → 5086 (5272) | 59,465,647 → 59,465,633 | 61,823 → 61,823 | 8,289,952 → 8,289,952 |
| tasks | 5422 (5684) → 5414 (5688) | 5404 (5620) → 5474 (5628) | 46,514,882 → 46,514,077 | 998 → 998 | 212,050 → 212,050 |
| school | 4956 (5104) → 4948 (5144) | 4916 (5084) → 4936 (5092) | 40,854,539 → 40,288,765 | 46,095 → 46,095 | 4,496,822 → 4,496,822 |
| digits | 4748 (4880) → 4712 (4844) | 4748 (4836) → 4726 (4900) | 1,357,895 → 1,357,881 | 211 → 211 | 124,172 → 124,172 |
| roster | 2604 (2732) → 2562 (2788) | 2604 (2796) → 2624 (2732) | 346,166,544 → 339,307,100 | 419,539 → 419,539 | 34,520,549 → 34,520,549 |

### Complete run 1

| Case | Unit | Before median / p95 / IQR | After median / p95 / IQR | Median change | Per second |
| --- | --- | --- | --- | --- | --- |
| check | ms | 2.98 / 5.11 / 1.00 | 3.14 / 5.73 / 0.90 | +5.2% | 278.5 → 281.3 |
| compile | ms | 9.78 / 16.98 / 3.22 | 9.21 / 14.98 / 2.27 | -5.9% | 94.9 → 102.6 |
| link | ms | 158.34 / 219.33 / 31.23 | 155.75 / 208.76 / 30.17 | -1.6% | 6.0 → 6.1 |
| build | ms | 1635.09 / 2155.05 / 286.81 | 1644.79 / 1952.47 / 173.97 | +0.6% | 0.6 → 0.6 |
| startup | ms | 1.10 / 1.76 / 0.28 | 1.14 / 2.65 / 0.35 | +3.4% | 798.2 → 793.3 |
| roster | ms | 37.20 / 61.15 / 6.03 | 34.43 / 62.16 / 6.58 | -7.5% | 25.4 → 26.3 |
| integer | µs | 128.48 / 500.32 / 59.76 | 96.49 / 337.38 / 61.05 | -24.9% | 4,929.8 → 6,324.9 |
| text | µs | 69.35 / 347.48 / 32.24 | 58.37 / 268.69 / 44.40 | -15.8% | 6,444.1 → 8,331.8 |
| array | µs | 177.04 / 483.71 / 70.45 | 127.78 / 442.14 / 61.76 | -27.8% | 4,503.4 → 5,483.8 |
| parse | µs | 604.10 / 1634.80 / 246.52 | 590.77 / 2109.74 / 242.08 | -2.2% | 1,286.3 → 1,230.0 |
| tasks | µs | 1170.11 / 4358.73 / 1018.76 | 1187.07 / 4787.90 / 1324.84 | +1.4% | 606.4 → 556.7 |
| school | µs | 522.66 / 1697.34 / 265.61 | 540.92 / 2011.50 / 221.09 | +3.5% | 1,397.7 → 1,287.6 |
| digits | µs | 87.44 / 356.54 / 62.74 | 71.35 / 429.08 / 60.02 | -18.4% | 5,823.4 → 7,022.4 |

### Complete run 2

| Case | Unit | Before median / p95 / IQR | After median / p95 / IQR | Median change | Per second |
| --- | --- | --- | --- | --- | --- |
| check | ms | 2.90 / 4.75 / 0.73 | 3.00 / 10.00 / 0.90 | +3.6% | 300.8 → 233.4 |
| compile | ms | 9.21 / 14.45 / 3.59 | 9.52 / 15.18 / 4.39 | +3.4% | 101.8 → 86.0 |
| link | ms | 150.42 / 249.71 / 23.48 | 153.87 / 230.53 / 26.90 | +2.3% | 6.1 → 6.1 |
| build | ms | 1548.44 / 2014.42 / 154.24 | 1572.90 / 1854.23 / 151.20 | +1.6% | 0.6 → 0.6 |
| startup | ms | 1.12 / 4.94 / 0.26 | 1.12 / 2.81 / 0.33 | +0.1% | 661.0 → 647.6 |
| roster | ms | 35.11 / 55.60 / 6.28 | 35.46 / 51.89 / 5.83 | +1.0% | 26.2 → 26.4 |
| integer | µs | 83.31 / 170.94 / 42.64 | 91.81 / 165.13 / 40.66 | +10.2% | 7,839.8 → 9,507.2 |
| text | µs | 47.96 / 92.51 / 22.39 | 51.60 / 96.49 / 23.15 | +7.6% | 18,168.4 → 16,660.2 |
| array | µs | 137.65 / 228.23 / 52.14 | 124.50 / 190.54 / 46.23 | -9.6% | 6,706.2 → 7,472.3 |
| parse | µs | 512.96 / 728.73 / 95.55 | 521.74 / 695.15 / 89.69 | +1.7% | 1,852.2 → 1,836.1 |
| tasks | µs | 686.02 / 1196.14 / 180.59 | 673.83 / 1124.20 / 187.84 | -1.8% | 1,325.9 → 1,357.3 |
| school | µs | 419.50 / 636.39 / 83.72 | 429.42 / 609.26 / 86.72 | +2.4% | 2,251.8 → 2,207.9 |
| digits | µs | 54.42 / 123.97 / 25.12 | 59.17 / 130.62 / 22.84 | +8.7% | 15,277.2 → 13,661.5 |

### Complete resources

| Case | Peak RSS KiB, run 1 | Peak RSS KiB, run 2 | Instructions | Allocations | Allocated bytes |
| --- | --- | --- | --- | --- | --- |
| integer | 2374 (2528) → 2528 (2656) | 2362 (2584) → 2528 (2712) | 9,122,301 → 9,122,305 | 151 → 151 | 38,352 → 38,352 |
| text | 2616 (2712) → 2636 (2712) | 2616 (2712) → 2632 (2712) | 2,473,144 → 2,473,148 | 150 → 150 | 283,207 → 283,207 |
| array | 2476 (2584) → 2640 (2712) | 2476 (2584) → 2616 (2712) | 11,545,106 → 9,210,410 | 273 → 273 | 1,025,552 → 1,025,552 |
| parse | 2616 (2712) → 2744 (2840) | 2632 (2712) → 2744 (2840) | 58,921,062 → 58,921,066 | 61,823 → 61,823 | 8,289,952 → 8,289,952 |
| tasks | 2970 (3224) → 2998 (3220) | 2982 (3224) → 3032 (3224) | 45,955,171 → 45,955,746 | 998 → 998 | 211,986 → 211,986 |
| school | 2488 (2584) → 2616 (2712) | 2502 (2584) → 2616 (2712) | 40,376,424 → 39,828,578 | 46,095 → 46,095 | 4,496,822 → 4,496,822 |
| digits | 2512 (2656) → 2518 (2656) | 2490 (2640) → 2518 (2708) | 772,290 → 772,294 | 211 → 211 | 124,172 → 124,172 |
| roster | 2192 (2228) → 2144 (2228) | 2132 (2228) → 2166 (2228) | 346,143,615 → 339,444,583 | 419,539 → 419,539 | 34,520,549 → 34,520,549 |

### Fresh process pairs

| Kit | Case | Median µs | p95 µs | IQR µs | Faster medians out of 6 |
| --- | --- | --- | --- | --- | --- |
| Lite | check | 2781.3 → 2682.9 | 6220.5 → 4506.5 | 694.7 → 670.9 | 4 |
| Lite | startup | 1722.0 → 1756.7 | 2891.0 → 4169.6 | 429.4 → 436.3 | 1 |
| Lite | integer | 110.7 → 106.4 | 221.7 → 195.5 | 55.2 → 55.0 | 4 |
| Lite | text | 60.8 → 62.2 | 148.4 → 135.2 | 26.3 → 26.7 | 2 |
| Lite | array | 161.6 → 133.7 | 295.0 → 231.8 | 52.9 → 49.4 | 6 |
| Lite | parse | 543.4 → 546.5 | 864.8 → 917.5 | 115.5 → 116.5 | 3 |
| Lite | tasks | 713.5 → 754.6 | 1680.6 → 1720.2 | 395.9 → 412.1 | 3 |
| Lite | school | 448.2 → 450.9 | 740.9 → 767.9 | 119.7 → 101.0 | 2 |
| Lite | digits | 68.3 → 66.8 | 179.4 → 178.6 | 32.5 → 36.0 | 2 |
| Complete | check | 2828.3 → 2742.2 | 6392.9 → 6044.5 | 1005.8 → 1027.3 | 4 |
| Complete | startup | 846.6 → 873.8 | 2151.0 → 2570.4 | 331.3 → 319.8 | 2 |
| Complete | integer | 101.8 → 105.7 | 247.1 → 298.5 | 54.3 → 55.1 | 3 |
| Complete | text | 56.3 → 64.6 | 171.8 → 165.1 | 23.8 → 29.6 | 1 |
| Complete | array | 154.1 → 137.2 | 377.0 → 282.9 | 55.9 → 50.4 | 5 |
| Complete | parse | 546.5 → 547.3 | 1029.7 → 957.1 | 115.2 → 120.7 | 1 |
| Complete | tasks | 715.6 → 715.2 | 3264.2 → 2920.4 | 451.7 → 471.8 | 3 |
| Complete | school | 437.6 → 450.4 | 838.1 → 1004.4 | 113.9 → 113.3 | 0 |
| Complete | digits | 65.1 → 68.2 | 196.4 → 210.9 | 37.1 → 35.2 | 3 |

### Resident pages after ten replies

| Kit | Case | Program | Other files | Anonymous mappings | Private dirty | PSS |
| --- | --- | --- | --- | --- | --- | --- |
| Lite | array | 3004 → 2996 | 1666 → 1656 | 156 → 156 | 3212 → 3204 | 3908 → 3887 |
| Lite | integer | 2978 → 2974 | 1660 → 1660 | 64 → 64 | 3094 → 3088 | 3786 → 3772 |
| Lite | parse | 2944 → 2988 | 1668 → 1680 | 208 → 208 | 3206 → 3248 | 3917 → 3950 |
| Lite | school | 3036 → 3000 | 1664 → 1668 | 184 → 184 | 3268 → 3240 | 3965 → 3936 |
| Complete | array | 780 → 844 | 1554 → 1566 | 156 → 156 | 972 → 1036 | 1568 → 1649 |
| Complete | integer | 780 → 844 | 1564 → 1560 | 64 → 64 | 880 → 944 | 1483 → 1543 |
| Complete | parse | 780 → 844 | 1584 → 1600 | 208 → 208 | 1024 → 1088 | 1631 → 1704 |
| Complete | school | 780 → 844 | 1584 → 1572 | 184 → 184 | 1000 → 1064 | 1609 → 1665 |

### Same CPU controls

| Kit | Case | Median µs | p95 µs | IQR µs | Median changes by CPU |
| --- | --- | --- | --- | --- | --- |
| Lite | startup | 2788.8 → 2762.9 | 4375.3 → 3821.5 | 470.3 → 459.6 | -1.1%, -1.0%, +1.4%, -0.0% |
| Lite | integer | 56.9 → 56.9 | 126.9 → 124.0 | 2.4 → 2.9 | -0.1%, -0.2%, -0.0%, -0.0% |
| Lite | array | 101.5 → 81.6 | 207.4 → 172.9 | 10.0 → 6.9 | -20.4%, -20.3%, -19.2%, -19.8% |
| Lite | school | 364.1 → 363.0 | 759.6 → 802.4 | 91.4 → 94.1 | -1.8%, -2.8%, +1.7%, -0.4% |
| Lite | parse | 497.5 → 496.9 | 1031.6 → 927.9 | 117.6 → 110.1 | +0.1%, -1.6%, +1.1%, -1.8% |
| Lite | digits | 19.2 → 19.4 | 92.3 → 69.9 | 9.2 → 7.8 | +2.9%, +1.4%, +0.4%, -1.0% |
| Lite | text | 24.1 → 24.9 | 49.1 → 53.1 | 4.3 → 4.6 | +4.6%, +2.8%, +3.1%, +3.0% |
| Complete | startup | 1861.5 → 1907.0 | 2531.3 → 2892.2 | 260.1 → 295.1 | +2.9%, +0.3%, +1.9%, -0.6% |
| Complete | integer | 57.1 → 57.3 | 144.9 → 125.9 | 2.8 → 3.3 | +0.3%, +0.1%, +0.3%, +0.4% |
| Complete | array | 100.4 → 80.7 | 202.9 → 158.3 | 7.8 → 6.4 | -20.7%, -20.2%, -18.9%, -19.5% |
| Complete | school | 361.9 → 357.4 | 645.0 → 667.5 | 95.9 → 85.4 | -1.3%, -3.7%, -1.0%, +0.3% |
| Complete | parse | 499.3 → 495.1 | 794.9 → 784.2 | 128.8 → 131.0 | +0.5%, -1.3%, -0.7%, -1.3% |
| Complete | digits | 19.6 → 19.7 | 86.3 → 76.3 | 6.5 → 7.1 | -0.2%, +0.1%, -0.1%, +0.5% |
| Complete | text | 24.0 → 24.4 | 44.1 → 55.7 | 4.1 → 4.1 | +3.4%, +1.6%, +0.2%, +3.3% |
