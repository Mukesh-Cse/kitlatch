# Connecting the camera and voice assistant

This is a specification for two later integrations. The [bench asset](print/README.md) has a working **digital print check**. There is no live camera, speech recognizer or language model in the Phase 1 service.

## Camera | Phase 4

**Why labelled bags.** A vision system that detects the presence of a bearing cannot reliably tell two nearly identical variants apart from a top-down picture. Read the identifier the plant already uses, if available. The [paper kit](print/bench.pdf) makes that hypothesis testable without a production line. This uses classical computer vision. No learned detector is claimed.

1. Mount one fixed camera. Survey a tray with known corners and measure distortion. Pin a resolution and test focus, exposure and lighting. Keep people outside the field of view. If the camera moves, repeat calibration.
2. On a valid capture request take three **distinct** frames, initially about 100 ms apart. Reject an unavailable or repeated device frame identifier. Never duplicate one image three times to obtain consensus. Keep the originals in memory only.
3. Detect the four ArUco anchors and check ID order, visible area and reprojection error. Use the [known geometry](print/README.md#optical-specification). If global registration fails, emit a capture error for the whole attempt. Record thresholds with a decoder revision after testing.
4. Warp to the canonical plane. Decode QR symbols in the six regions, using sufficient padding for the quiet zone. A code is usable only inside a single region with a valid SKU. Reject overlaps, multiple candidates, incomplete symbols and ambiguity. Omit the address in the affected frame. A missing read cannot prove that a pocket is physically empty.
5. The Python process sends observations through the [MQTT contract](protocol.md#mqtt-5). The controller compares them to the published recipe in Rust. This isolates camera library changes from the human confirmation policy.
6. Evaluate regional decoding against whole-frame detection. If cropping cuts QR borders or raises errors, revert and publish the comparison. If a plant cannot provide readable tags, collect consented examples before considering a learned detector. Detection alone must never silently become SKU verification.

**Hard limit.** A mislabelled bag can match in every frame. The operator must compare the physical part and the approved work instruction. This project cannot replace an industrial interlock or certify safe assembly.

## Voice | Optional Phase 5 extension

**One useful task.** A gloved operator can ask “Which pockets need checking?” while repositioning parts. Start in one agreed language. Keep every operation available by touch and keyboard. Measure whether voice helps before spending time on a larger vocabulary.

Use a local Whisper-compatible recognizer, for example faster-whisper in a separately installed Python environment. Use a local language model with constrained function calling only if a real, licensed model fits the test machine. Keep recognizer, model and prompt versions with evaluation records. Avoid a cloud data path by default.

### Intent and evidence boundary

1. Show an explicit microphone indicator while the operator holds a key or button. Limit each utterance to a short duration, initially six seconds. Transcribe locally. Release audio from memory on completion or cancellation. Do not retain transcripts in logs.
2. Display the transcript. For an unclear slot or ambiguous instruction, ask for a repeat or offer the pocket picker. A model confidence number alone cannot authorize an operation.
3. Constrain the model to exactly one of three structured outputs. An example valid selection is `{"tool":"explain_slot","slot":"A2"}`. Allow `list_issues` with no arguments, `explain_slot` with one enum slot or `unsupported` with no arguments. Reject free text, additional keys, a second call and arbitrary identifiers.
4. The application supplies the currently displayed kit and scan after authentication. The model cannot select a station, actor, kit, URL or SQL query. A narrow, read-only adapter retrieves the current assessment, rechecks permission and refuses an answer if the displayed attempt changed. Pass the minimum evidence required to the renderer. The model process receives neither the user's API credentials nor a write-capable tool.
5. Render a sentence from the validated evidence, including the actual slot and codes. For the swapped fixture, A2 should report observed 6202-ZZ and expected 6202-2RS. Keep the source pocket highlighted. Do not treat generated descriptions as the basis for release. No autonomous sign-off, automatic correction or model-authored inventory mutation exists.
6. Expire late results against the selected scan ID, cancel on sign-out and stop on timeouts. Disable the voice feature if models are unavailable. A failed transcript cannot change a tray state.

### Evaluation and decision to keep it

Use consented test utterances with multiple speakers, typical bench noise and held-out paraphrases. Include “A two” versus “B two”, an unrecognized slot, the wrong language, silence, disconnected audio, “confirm this kit”, a request for another station and a scan change during inference. Record word error rate, exact intent and slot accuracy, unsupported-request abstention, evidence agreement, end-to-end p95 and blocked write attempts.

Compare the LLM with a simple phrase matcher on the same recorded inputs. If the constrained model adds little accuracy or introduces too much delay, keep the direct controls and publish that trade-off. A credible negative result is stronger than an unused chatbot.
