# Pending PRD suggestions

These were suggested in the "Camphore PRD" Claude Doc (revision 90) and have not been accepted. **They are not in scope.** Do not implement them until the maintainer accepts them.

When one is accepted: move it into [PRD.md](PRD.md), add a row to [PROGRESS.md](../PROGRESS.md), and remove it from here.

## Proposed requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| CAP-020 | Quad-Bayer mode policy: choose binned or full-resolution remosaic by scene class and zoom | P1 | 3 |
| CAP-021 | Use sensor HDR modes (such as dual conversion gain) where the HAL exposes them | P2 | 3 |
| CAP-022 | Flash and no-flash fusion with flash color matching | P2 | 6 |
| CAP-023 | Focus breathing compensation using the lens data in the device pack | P2 | 3 |
| PIPE-024 | Region-aware processing: masks for skin, hair, sky, foliage, text and buildings set per-region denoise, detail and tone limits. Classical masks in Phase 2, model masks in Phase 4 | P1 | 2 to 4 |
| PIPE-025 | Highlight reconstruction: rebuild clipped channels from unclipped channels and short exposures, preserving hue | P1 | 2 |
| PIPE-026 | Hue-preserving tone mapping and gamut-clip handling, so bright saturated colors do not shift hue | P1 | 2 |
| PIPE-027 | Sensor pattern noise and crosstalk correction (row, column and fixed-pattern) from device-pack calibration | P1 | 2 to 3 |
| PIPE-028 | Dark current and temperature-aware black level, plus a pixel response gain map when calibrated | P2 | 3 |
| PIPE-029 | Autofocus-pixel interpolation where the RAW stream contains uncorrected focus pixels (detected by the Phase 0 probe) | P2 | 3 |
| PIPE-030 | Alias control: alias-aware merge weights and demosaic, verified on a zone-plate chart | P1 | 3 |
| PIPE-031 | Rolling-shutter correction in alignment for stills, using per-row gyro data | P2 | 3 |
| PIPE-032 | Longitudinal chromatic aberration (purple fringing) suppression in the lens stage | P1 | 3 |
| PIPE-033 | Face-aware local exposure: lift backlit faces within a capped strength | P1 | 2 |
| PIPE-034 | No beautification: no skin smoothing, face reshaping or eye enhancement anywhere in the pipeline, enforced by a skin-texture retention test | P0 | 2 |
| PIPE-035 | Two-lens detail fusion in the zoom range where two lenses overlap, using registered telephoto detail | P2 | 6 |
| COL-013 | Mixed-lighting white balance: local white-point adaptation with a capped strength | P2 | 4 |
| COL-014 | Memory-color rendering for sky, foliage and skin, bounded and driven by region masks | P2 | 4 |
| EXT-002 | Macro mode on the ultrawide with minimum-focus-distance awareness and close-focus autofocus. | P2 | 6 |
| EXT-003 | Panorama with exposure and white balance locked across the sweep, plus seam blending. | P2 | 6 |
| EXT-004 | Action and burst modes with fast continuous capture and best-frame picking. | P2 | 6 |
| EXT-005 | Audio extras: wind noise reduction and stereo recording where the microphones allow. | P2 | 6 |

## Appendix A. Feature coverage

Of 140 features checked, 94 are covered, 21 are partial, 22 are gaps with new requirements, and 3 are not planned. The first 100 come from the maintainer’s checklist and the last 40 are additions. Gap rows point to the requirement IDs added in 7.6, 8.5, 9.6 and 23.

### A.1 Capture, merge and noise

| Feature | Status | Where |
| --- | --- | --- |
| 1. RAW image processing | Covered | 8.2, PIPE-001 to PIPE-013 |
| 2. Advanced demosaicing | Covered | 8.2 stage 4, PIPE-005 |
| 3. Multi-frame HDR | Covered | 8.2 stage 3, PIPE-008, CAP-011 |
| 4. Smart HDR | Covered | 7.4 burst planner, CAP-010 |
| 5. Zero shutter lag | Covered | 7.3, CAP-005, CAP-009 |
| 6. Multi-frame noise reduction | Covered | 8.2 stage 3, PIPE-007 |
| 7. Spatial noise reduction | Covered | 8.2 stage 5, PIPE-009 |
| 8. Temporal noise reduction | Covered | 8.2 stage 3, 14.2 for video |
| 9. Luminance noise reduction | Covered | 8.2 stage 5 |
| 10. Chroma noise reduction | Covered | 8.2 stage 5 |
| 11. Texture-aware denoising | Partial | 8.2 stage 5 keeps grain; region masks in PIPE-024 |
| 12. Motion-aware frame fusion | Covered | 8.2 stage 3, PIPE-007 |
| 13. Ghosting detection and removal | Covered | 8.2 stage 3, PIPE-007 |
| 14. Multi-frame super-resolution | Covered | 11.6, PIPE-015 |
| 15. Computational zoom | Covered | 11.6, 11.7 |
| 16. Exposure fusion | Covered | 8.2 stage 3, PIPE-008 |

### A.2 Tone mapping and detail

| Feature | Status | Where |
| --- | --- | --- |
| 17. Highlight reconstruction | Gap | PIPE-025 |
| 18. Shadow detail recovery | Covered | 8.2 stage 7 |
| 19. Adaptive tone mapping | Covered | 8.2 stage 7, PIPE-011 |
| 20. Local tone mapping | Covered | 8.2 stage 7 |
| 21. Global tone mapping | Covered | 8.2 stage 7 |
| 22. Highlight roll-off | Covered | 8.2 stage 7 |
| 23. Shadow lifting | Covered | 8.2 stage 7 |
| 24. HDR-to-SDR rendering | Covered | 9.5, COL-009 |
| 25. Edge-aware sharpening | Covered | 8.2 stage 10, PIPE-013 |
| 26. Texture-aware sharpening | Partial | 8.2 stage 10 texture control; region masks in PIPE-024 |
| 27. Adaptive sharpening | Covered | 8.2 stage 10 |
| 28. Microcontrast enhancement | Covered | 8.2 stage 10 |
| 29. Deconvolution | Covered | 8.2 stage 10, MTF-aware restoration |
| 30. Ringing and halo suppression | Covered | 8.2 stage 10, 8.3 |
| 31. False detail suppression | Covered | 8.3, hallucination checks in section 20 |
| 32. Fine texture preservation | Covered | 8.3, 8.2 stage 5 |

### A.3 Texture and sensor corrections

| Feature | Status | Where |
| --- | --- | --- |
| 33. Text and typography preservation | Partial | 8.3 rules; region masks in PIPE-024 |
| 34. Skin texture preservation | Partial | 8.3; PIPE-024, PIPE-034 |
| 35. Hair and foliage detail preservation | Partial | 12.1 hair matting for portraits; PIPE-024 for stills |
| 36. Dead pixel correction | Covered | 8.2 stage 1, device-pack defect map |
| 37. Hot pixel removal | Covered | 8.2 stage 1 |
| 38. Black-level correction | Covered | 8.2 stage 1, PIPE-004 |
| 39. White-level correction | Covered | 8.2 stage 1, PIPE-004 |
| 40. Pixel response non-uniformity correction | Gap | PIPE-028 |
| 41. Lens shading correction | Covered | 8.2 stage 1 |
| 42. Lens distortion correction | Covered | 8.2 stage 9, PIPE-014 |
| 43. Chromatic aberration correction | Covered | 8.2 stage 9 for lateral; PIPE-032 for longitudinal |
| 44. Vignetting correction | Covered | 8.2 stage 1, 11.4 |
| 45. Moire reduction | Covered | 8.2 stage 4, PIPE-030 |
| 46. Aliasing reduction | Gap | PIPE-030 |
| 47. Demosaicing artifact removal | Covered | 8.2 stage 4 |
| 48. Debanding | Covered | 8.2 stage 12 dither, 10.2 flicker safety |

### A.4 Artifacts and color

| Feature | Status | Where |
| --- | --- | --- |
| 49. Deblurring | Partial | Lens blur restoration in stage 10 and CAP-009; no learned motion deblur in v1 |
| 50. Flare suppression | Not planned | See the note after A.9 |
| 51. Reflection removal | Not planned | See the note after A.9 |
| 52. Dehazing | Not planned | See the note after A.9 |
| 53. Sensor-specific color calibration | Covered | COL-001, section 18 |
| 54. Custom color science | Covered | Section 9, COL-010 |
| 55. Intelligent auto white balance | Covered | 10.3 |
| 56. Skin tone protection | Covered | 9.4, COL-005 |
| 57. Hue correction | Covered | COL-006, 8.2 stage 8 |
| 58. Adaptive saturation mapping | Covered | 8.2 stage 8 |
| 59. Color noise reduction | Covered | 8.2 stage 5 |
| 60. Per-lens color matching | Covered | 10.3, 11.4, COL-011 |
| 61. Color adaptation | Partial | 10.3 and 8.2 stage 6; mixed lighting in COL-013 |
| 62. 3D LUT color rendering | Covered | COL-003, PIPE-012 |
| 63. Filmic tone curves | Covered | 8.2 stage 7, 9.3 looks |
| 64. Gamut mapping | Partial | 9.1 and 8.2 stage 12; hue-preserving clipping in PIPE-026 |

### A.5 Night, zoom and portrait

| Feature | Status | Where |
| --- | --- | --- |
| 65. Adaptive night capture | Covered | 7.4 |
| 66. Multi-frame night stacking | Covered | 8.2 stage 3 |
| 67. Long exposure fusion | Covered | CAP-014, CAP-018 |
| 68. Handshake compensation | Covered | 8.2 stage 2, CAP-012 |
| 69. Low-light detail reconstruction | Covered | 8.2 stages 3, 5 and 10 |
| 70. Night color restoration | Partial | 8.2 stages 5 and 6; night color tuning is left to profiles |
| 71. Dark current correction | Gap | PIPE-028 |
| 72. Adaptive exposure stacking | Covered | 7.4, CAP-010, CAP-011 |
| 73. Detail-aware upscaling | Covered | 11.6, no generative upscaling |
| 74. Multi-camera lens fusion | Partial | 11.3 handoff; detail fusion in PIPE-035 |
| 75. Zoom-aware image reconstruction | Covered | 11.6 |
| 76. Digital zoom noise reduction | Covered | 11.6, 8.2 stage 5 |
| 77. Adaptive resolution reconstruction | Covered | 11.6 |
| 78. Depth estimation | Covered | 12.1 |
| 79. Subject segmentation | Covered | 12.1, 12.4 |
| 80. Hair-edge refinement | Covered | 12.1, 12.3 |

### A.6 Portrait, AI and adaptive processing

| Feature | Status | Where |
| --- | --- | --- |
| 81. Depth-aware noise reduction | Partial | Portrait mode only |
| 82. Depth-aware sharpening | Partial | Portrait mode only |
| 83. Natural bokeh reconstruction | Covered | 8.2 stage 11, section 12 |
| 84. Portrait-specific tone mapping | Covered | 8.2 stage 7 face protection, 12.2 |
| 85. Semantic scene analysis | Partial | 10.1 scene classes; region masks in PIPE-024 |
| 86. AI-based denoising | Covered | 6.1 ML runtime, PIPE-023 |
| 87. AI-based demosaicing | Partial | PIPE-023 supports it; no model chosen |
| 88. AI-based motion detection | Partial | Classical motion measure in 10.1 |
| 89. AI-based blur detection | Partial | Classical sharpness estimate in CAP-009 |
| 90. Local exposure optimization | Covered | 8.2 stage 7, PIPE-033 |
| 91. Scene-adaptive processing | Covered | 10.1, 7.4 |
| 92. Adaptive algorithm selection | Covered | 8.2 stage 4 quality tier, section 19 |
| 93. Multi-frame alignment | Covered | 8.2 stage 2, PIPE-006 |
| 94. Frame quality assessment | Covered | 8.2 stage 2 |
| 95. Best-frame selection | Covered | CAP-009 |
| 96. Optical blur compensation | Covered | 8.2 stage 10, section 16 blur data |

### A.7 Calibration and sensor extras

| Feature | Status | Where |
| --- | --- | --- |
| 97. Rolling-shutter compensation | Gap | PIPE-031 for stills; video is in 14.3 |
| 98. Sensor calibration | Covered | Sections 16 and 18 |
| 99. Lens-specific processing profiles | Covered | Sections 16 and 17 |
| 100. Adaptive processing guardrails | Covered | 2.3, 8.3, section 17 bounds |
| 101. Row, column and fixed-pattern noise | Gap | PIPE-027 |
| 102. Crosstalk correction | Gap | PIPE-027 |
| 103. Autofocus pixel interpolation | Gap | PIPE-029 |
| 104. Quad-Bayer mode choice and remosaic | Partial | CAP-016; policy in CAP-020 |
| 105. Sensor HDR modes | Gap | CAP-021 |
| 106. Flash and no-flash fusion | Gap | CAP-022; flash itself is CAP-015 |
| 107. Focus breathing compensation | Gap | CAP-023 |
| 108. Longitudinal chromatic aberration | Gap | PIPE-032 |
| 109. Hue-preserving highlight handling | Gap | PIPE-026 |
| 110. Mixed-lighting white balance | Gap | COL-013 |
| 111. Memory colors for sky, foliage and skin | Gap | COL-014 |
| 112. Backlit face lift | Gap | PIPE-033 |

### A.8 Modes and output

| Feature | Status | Where |
| --- | --- | --- |
| 113. Per-region noise models | Gap | PIPE-024 |
| 114. No beautification rule | Gap | PIPE-034 |
| 115. Macro mode | Gap | EXT-002 |
| 116. Action and burst modes | Gap | EXT-004 |
| 117. Motion photos | Covered | 13.5 |
| 118. Panorama | Gap | EXT-003 |
| 119. Night portrait | Partial | 7.4 night class with section 12 portrait |
| 120. Night video | Covered | 14.5 |
| 121. 10-bit HEIC and AVIF | Covered | PIPE-016 |
| 122. ICC and Display P3 tagging | Covered | 9.1, 13.3 |
| 123. EXIF and XMP correctness | Covered | 8.2 stage 12, 13.3 |
| 124. Video temporal consistency | Covered | 14.2 |
| 125. Smooth video exposure and white balance | Covered | 14.4 |
| 126. HDR video (HLG) | Covered | 14.1, 14.2 |
| 127. Log video profile | Partial | HLG is covered; a log profile is not planned for v1 |
| 128. Flicker handling in video | Covered | 10.2 flicker safety |

### A.9 Video, audio and measurement

| Feature | Status | Where |
| --- | --- | --- |
| 129. Wind noise reduction | Gap | EXT-005 |
| 130. Stereo and spatial audio | Partial | Audio with microphone selection in 14.7; extras in EXT-005 |
| 131. Cinematic rack focus | Covered | 14.6 |
| 132. Slow motion | Covered | 14.1, 14.6 |
| 133. Time-lapse | Covered | 14.6 |
| 134. Sharpness, halo and banding metrics | Covered | Section 20 |
| 135. Noise power spectrum and dynamic range metrics | Partial | Section 20 covers noise and color; these two are not named |
| 136. Shutter lag and shot-to-shot time | Covered | Section 19, 7.6 acceptance |
| 137. Viewfinder matches the final image | Covered | 13.1 exposure simulation, COL-008 |
| 138. Document mode | Covered | EXT-001 |
| 139. Astro mode | Covered | CAP-018 |
| 140. Tripod mode | Covered | CAP-014 |

Not planned for v1. Flare suppression, reflection removal and dehazing need generative or learned restoration that conflicts with the no-invented-detail rule in 2.3, or they add halos. They can return as optional ML stages through PIPE-023 if a model passes the hallucination checks in section 20.
