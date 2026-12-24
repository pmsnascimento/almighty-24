# Publishing on Google Play

This page lists what the repository already has for Google Play and what must still be done in the Play Console. The listing texts, answers and graphics are in `store/play/`.

## What is ready in the repository

| Need | Status |
|---|---|
| App bundle (`.aab`) | `gradle :app:bundlePlayRelease` makes `app/build/outputs/bundle/playRelease/app-play-release.aab` (unsigned; it is signed with the upload key outside this repository). |
| Target API level | `targetSdk` and `compileSdk` are 36. Google Play requires API 36 for new apps and updates from 31 August 2026. |
| No self-update | Play does not allow an app to update itself outside Play. The `play` build has no update check, no "Updates" setting and no "All versions" link. The `direct` build (the APK on GitHub Releases) keeps them. |
| Few permissions | The `play` build has no `INTERNET` permission and no advertising ID. Its only permission is `VIBRATE` (a normal permission, no question to the player), used for the vibration that follows the sounds. |
| Big screens | Android 16 ignores the portrait lock on tablets and foldables. In a narrow window each screen is limited to 560 dp wide and centred. In a wide window (at least 600 dp and 1.25 times wider than tall) the cockatiel goes to one side and the game or menu to the other (`Adaptive` in `Layout.kt`). Settings has "Hand used to play" and "Size". `TabletScreenshotTest` checks a 1280 x 800 dp landscape window (right and left hand, huge size) and `ShortScreenshotTest` a short window. |
| Privacy policy | https://pmsnascimento.github.io/almighty-24/privacy.html (Portuguese and English). It says the Google Play and Store builds do not use the internet. |
| Listing texts | `store/play/listing.md` (pt-PT and English), with the answers for the Console forms. |
| Graphics | `store/play/icon-512.png`, `feature-graphic-pt.png`, `feature-graphic-en.png`, `screenshots/phone-*.png`. |
| Families Policy | No ads, no accounts, no purchases, no third-party code, no personal data, no permissions, no links to the web from game screens. The Play and Store builds show no outside links at all (the source and releases buttons in About are hidden). Material that is not meant to be public (notes about other apps, personal data) is kept out of the repository. |

## Two builds, two signatures

- `direct`: the APK on GitHub Releases, signed with the release key. It updates itself from GitHub.
- `play`: the bundle for Google Play. Play re-signs it with the app signing key that Google holds, so an install from Play and an install from GitHub cannot update each other. Say so in the release notes if both are offered.

Both use the same `applicationId`. The version code is shared, so raise `versionCode` for every upload.

## What must be done in the Play Console (needs the developer account)

1. **Developer account.** Create it and pay the one-time fee. A personal account shows the legal name of its owner publicly, and a public contact e-mail is required. An organisation account shows the organisation name. Decide this before the first upload because it is public. Complete the identity verification.
2. **Testing rule for new personal accounts.** A personal account created after 13 November 2023 must run a closed test with at least 12 testers who stay opted in for 14 days in a row before it can ask for production access. Organisation accounts do not have this rule (check the current Play Help page).
3. **Create the app.** Name "Almighty 24", default language Portuguese (Portugal), type App, free.
4. **App signing.** Use Play App Signing (the default). Upload the first bundle signed with the upload key. The upload key can be the existing release key, or a new one kept in the private secrets repository and the vault. Never commit it.
5. **Store listing.** Paste the texts from `store/play/listing.md` and add the graphics. Add the privacy policy URL.
6. **App content forms.** Privacy policy, ads (none), target audience (5 and under, 6 to 8, 9 to 12), content rating questionnaire, Data safety (nothing collected or shared), government, news and health apps (no). Answers are in `store/play/listing.md`.
7. **Release.** Upload the `.aab` to the closed test track first, add the testers, wait the 14 days if the account needs it, then ask for production access and roll out.

## Before each upload

```
sh tools/test-all.sh
gradle :app:bundlePlayRelease
```

Then sign the bundle with the upload key and upload it. Not tested: an install from Play, the Console review, and real tablets or foldables.
