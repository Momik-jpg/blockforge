# Mobile App Development (iOS & Android): Essential Tools, Stand Dezember 2026

Research method: built-in WebSearch/WebFetch only (no Firecrawl/Perplexity/Bright Data). About 15 tool calls. Some figures come from search-tool summaries of official pages; where I fetched the page directly, that is noted. All figures carry the year they apply to.

## Native: Android Studio + Kotlin + Jetpack Compose; Xcode + Swift + SwiftUI. Current versions and store requirements

### Takeaway
Store rules set the native baseline for 2026. Since 28 April 2026, Apple requires uploads built with Xcode 26 and the iOS 26 SDK (or the matching tvOS, visionOS or watchOS 26 SDK). Since 31 August 2026, Google Play requires new apps and updates to target Android 16 (API 36). Exact point versions for December 2026 (Xcode 26.x, Android Studio, Kotlin, Compose BOM) are only partly confirmed.

### Cited Findings
- **Apple (2026):** From 28 April 2026, apps uploaded to App Store Connect must be built with Xcode 26 or later, using an SDK for iOS 26, iPadOS 26, tvOS 26, visionOS 26 or watchOS 26 — [Apple Developer: Upcoming requirements](https://developer.apple.com/news/upcoming-requirements/?id=04282026a); [Apple: Submitting](https://developer.apple.com/app-store/submitting); announced Feb 2026 — [9to5Mac](https://9to5mac.com/2026/02/03/apple-to-update-minimum-sdk-requirements-for-all-app-store-submissions/)
- **Apple forum report (2026, unverified):** A forum thread says TestFlight blocked a build from installing even though the upload succeeded. The same thread is unsure whether enforcement started 1 or 28 April. Apple's dated pages say 28 April — [Apple Developer Forums](https://developer.apple.com/forums/thread/814972)
- **Google Play (2026):** New apps and app updates must target Android 16 (API level 36) by 31 August 2026. Existing apps must target at least API 35 to stay visible to new users. Developers could request an extension to 1 November 2026. Wear OS and Android Automotive OS need API 35; Android TV and Android XR need API 34 — [Play Console Help: Target API level requirements](https://support.google.com/googleplay/android-developer/answer/11926878?hl=en); [Android Developers: target SDK](https://developer.android.com/google/play/requirements/target-sdk)
- **Kotlin 2.3.0 (Dec 2025):** Released December 2025. The Kotlin plugin ships bundled with IntelliJ IDEA and Android Studio — [JetBrains Kotlin blog](https://blog.jetbrains.com/kotlin/2025/12/kotlin-2-3-0-released/)
- **Android Studio (late 2026, unverified):** A search summary of an undated Android Studio release page lists "Quail 4" as stable, "Rabbit 1" as RC and Android Gradle Plugin 9.4.0 as stable. I did not open the page, so treat this as unverified — [Android Studio releases](https://developer.android.com/studio/releases)
- **Stack Overflow Developer Survey 2025 (fetched directly), all respondents / professional devs:** Kotlin 10.8% / 11.5%; Swift 5.4% / 5.7%; Dart 5.9% / 6.1%. IDEs: Android Studio 15% / 14.8%; Xcode 10% / 10.6% — [Stack Overflow Survey 2025, Technology](https://survey.stackoverflow.co/2025/technology/)
- **Stack Overflow Survey 2024 (fetched directly), all / professional:** SwiftUI 4.3% / 4.3% under "Other frameworks and libraries" — [Stack Overflow Survey 2024, Technology](https://survey.stackoverflow.co/2024/technology)
- **Kotlin on iOS (2026):** JetBrains' State of Kotlin 2026 report says Kotlin's presence in the top 10,000 App Store apps nearly tripled between early 2024 and mid-2026, growing faster than Flutter and React Native. This is a vendor report; I saw only the search summary — [State of Kotlin 2026 (PDF)](https://kotlinlang.org/assets/state-of-kotlin-2026.pdf)

### Inferences
- In December 2026, the native baseline is Xcode 26 with the iOS 26 SDK, and Android Studio with Kotlin 2.x, Compose and targetSdk 36. Apple usually raises the SDK minimum each spring (here April 2026). By that pattern, a requirement for Xcode 27 or the iOS 27 SDK around April 2027 is likely, but I have not seen it announced.
- Android Studio is the most-used mobile IDE in the 2025 Stack Overflow survey (15%), ahead of Xcode (10%).

### Gaps
- I could not confirm the exact current Xcode 26.x point release, Swift version (6.x), Android Studio version (Quail 4 is unverified), Compose BOM or Jetpack Compose version for December 2026.
- I found no primary usage share for Jetpack Compose vs. XML Views, or for SwiftUI vs. UIKit, in 2025 or 2026. Stack Overflow 2025 apparently did not ask about these frameworks (see the next section).

## Cross-platform framework usage shares (Flutter, React Native + Expo, KMP/Compose Multiplatform, .NET MAUI, Ionic/Capacitor)

### Takeaway
The latest verified primary percentages come from the Stack Overflow Survey 2024: Flutter 9.4%, React Native 8.4%, .NET MAUI 3.1%, Xamarin 2.9%, Ionic 2.5%, Capacitor 1.8% (all respondents). The 2025 survey does not appear to ask about mobile and cross-platform frameworks (Flutter shows up only as a 0% write-in under web frameworks). I found no 2025 or 2026 primary percentages for Kotlin Multiplatform.

### Cited Findings
- **Stack Overflow 2024, "Other frameworks and libraries" (fetched directly), all respondents / professional devs:** Flutter 9.4% / 9.4%; React Native 8.4% / 9.0%; .NET MAUI 3.1% / 3.4%; Xamarin 2.9% / 3.2%; Ionic 2.5% / 2.8%; Capacitor 1.8% / 2.0%. Kotlin Multiplatform was not in the fetched part of the page — [Stack Overflow Survey 2024, Technology](https://survey.stackoverflow.co/2024/technology)
- **Stack Overflow 2025 (fetched in two parts):** I found no "Other frameworks and libraries" section with mobile frameworks. Flutter appears only in the web-frameworks write-in table at 0% "have used". Dart (the Flutter language) has 5.9% usage — [Stack Overflow Survey 2025, Technology](https://survey.stackoverflow.co/2025/technology/)
- **Unverified secondary claim:** A vendor blog says Stack Overflow 2025 shows Flutter at 13.55% and React Native at 14.51%. I could not find these numbers on the official pages, so treat them as unverified or likely wrong — [quashbugs.com](https://quashbugs.com/blog/flutter-vs-react-native-statistics); [tms-outsource.com](https://tms-outsource.com/blog/posts/flutter-statistics/)
- **Unverified secondary claim:** A blog post gives "~46% Flutter" (attributed to Statista) and KMP adoption of "12% (2023) → 23% (2025)". No primary source is named — [dev.to post](https://dev.to/3lvv0w/flutter-vs-react-native-vs-kotlin-multiplatform-and-more-in-2025-what-should-you-choose-28i4)
- **JetBrains State of Developer Ecosystem 2025:** The survey ran April–June 2025 with 24,534 respondents. The report's landing page shows no figures for mobile or cross-platform frameworks. Its sections are Tools and Trends, AI, Productivity, and Life and Work — [devecosystem-2025.jetbrains.com](https://devecosystem-2025.jetbrains.com/); [JetBrains Research blog](https://blog.jetbrains.com/research/2025/10/state-of-developer-ecosystem-2025/)
- **JetBrains DevEco 2023 (older, secondary):** More than 50% of mobile developers used cross-platform frameworks. Flutter and React Native were the top two. Unity was used by 10% — [TechRepublic](https://techrepublic.com/article/jetbrains-state-of-developer-ecosystem-2023-android-ios-mobile)
- **Kotlin docs (page dated 08 Dec 2026):** The page gives no usage percentages, only qualitative statements. Milestones: KMP Stable in November 2023; Flutter 1.0 in December 2018; React Native open-sourced in March 2015; .NET MAUI GA on 23 May 2022. Named KMP users include Duolingo, McDonald's, Netflix, Forbes and Cash App — [kotlinlang.org: cross-platform frameworks](https://kotlinlang.org/docs/multiplatform/cross-platform-frameworks.html)
- **KMP and Compose Multiplatform (2025):** The JetBrains roadmap for 2025 included Compose Multiplatform for iOS reaching Stable and KMP support in IntelliJ IDEA and Android Studio. JetBrains dropped its plan for a standalone KMP IDE (Fleet) — [JetBrains Kotlin blog, Feb 2025](https://blog.jetbrains.com/kotlin/2025/02/kotlin-multiplatform-tooling-shifting-gears/)
- **React Native and Expo versions (2026):** Expo SDK 55 ships React Native 0.83 and React 19.2 and drops the Legacy Architecture. SDK 54 / RN 0.81 was the last with Old Architecture support. Hermes v1 is opt-in. Expo UI's Jetpack Compose support moved to beta. SDK 56 ships React Native 0.85 — [Expo changelog SDK 55](https://expo.dev/changelog/sdk-55); [Expo: Upgrading to SDK 55](https://expo.dev/blog/upgrading-to-sdk-55); [Expo changelog SDK 56](https://expo.dev/changelog/sdk-56)
- **Flutter versions (2026, partly unverified):** A flutter-announce post (around 20 May 2026) lists Flutter 3.44.0 stable. A Flutter docs page mentions "Release 3.50" dated 11 November 2026. The search summary conflicts with other pages, so 3.50 is unverified — [flutter-announce](https://groups.google.com/g/flutter-announce); [Flutter docs: What's new](https://docs.flutter.dev/release/whats-new)
- **Apple SDK requirement and Expo:** Expo published a dedicated post on the App Store Connect minimum SDK 26 requirement — [Expo blog](https://expo.dev/blog/app-store-connect-minimum-sdk-26)

### Inferences
- Flutter and React Native remain the two leading cross-platform frameworks, at roughly equal levels (~8–9% of all developers in SO 2024). The relative order between them depends on the survey.
- KMP/Compose Multiplatform is growing (stable status, a tooling push, and vendor data on App Store presence), but I found no independent percentage for it.
- Xamarin was discontinued in 2024 (support ended May 2024; general knowledge, not verified here). .NET MAUI is its successor.

### Gaps
- I found no primary 2025 or 2026 percentages for Flutter, React Native, KMP, MAUI or Ionic. The SO 2025 question is missing; the JetBrains DevEco 2025 mobile breakdown is probably in the Data Playground or the raw data but not in the report text. The SO Survey 2026 was not checked.
- Expo usage share among React Native developers was not found (the State of React Native survey was not checked).

## Backend/services, CI/CD and release, testing, crash reporting and analytics

### Takeaway
Firebase is clearly the most-used backend-as-a-service among developers, ahead of Supabase (SO 2025: Firebase 13.1% vs. Supabase 5.4% under cloud development). For CI/CD (fastlane, EAS, Xcode Cloud, Bitrise), testing (Espresso, XCTest, Appium, Maestro, Detox) and crash reporting (Crashlytics, Sentry), I found no primary usage percentages within the call budget.

### Cited Findings
- **Stack Overflow 2025, cloud development (fetched directly), all / professional:** Firebase 13.1% / 13.3%; Supabase 5.4% / 5.4% — [Stack Overflow Survey 2025](https://survey.stackoverflow.co/2025/technology/)
- **Stack Overflow 2025, databases (fetched directly), all / professional:** Supabase 6% / 6.1%; Cloud Firestore 5.7% / 5.7%; Firebase Realtime Database 5% / 4.7% — [Stack Overflow Survey 2025](https://survey.stackoverflow.co/2025/technology/)
- **Expo SDK 55 (2026):** The release adds expo-brownfield for embedding Expo in existing native apps. EAS is Expo's build, submit and update service; this is product knowledge only, with no usage figures — [Expo changelog SDK 55](https://expo.dev/changelog/sdk-55)

### Inferences
- A typical 2026 stack has these layers. They are tool roles, not usage measurements:
  - **Backend:** Firebase (Auth, Firestore, FCM, Crashlytics, Analytics) or Supabase (Postgres)
  - **Build and release:** fastlane, or EAS for Expo, or Xcode Cloud for Apple-only, or Bitrise or GitHub Actions
  - **Testing:**
    - Platform: XCTest/XCUITest (iOS) and Espresso/Compose UI Test (Android)
    - Cross-platform E2E: Appium, Maestro, Detox (React Native)
  - **Monitoring:** Firebase Crashlytics, Sentry
- Supabase is the most visible open-source alternative to Firebase. Its database share in SO 2025 (6%) is at the level of Firestore.

### Gaps
- I found no primary usage percentages for fastlane, Expo EAS, Xcode Cloud, Bitrise, Codemagic, Espresso, XCTest, Appium, Maestro, Detox, Crashlytics or Sentry. Possible sources not checked: JetBrains DevEco Data Playground, the State of React Native survey, and Sentry's or Firebase's own statements.
- Firebase Dynamic Links was shut down in August 2025 (general knowledge, not verified here).

## Store and distribution tools (Google Play Console, App Store Connect, TestFlight)

### Takeaway
Distribution goes through each platform's own console: App Store Connect with TestFlight for beta, and Google Play Console with testing tracks. Both enforce yearly SDK and target-API minimums, so these consoles set the tooling baseline.

### Cited Findings
- **App Store Connect (2026):** Uploads require Xcode 26 and an OS 26 SDK from 28 April 2026 — [Apple Developer](https://developer.apple.com/news/upcoming-requirements/?id=04282026a)
- **App Store submissions:** Apple lets developers submit additional items while another submission is in progress — [Apple: Submitting](https://developer.apple.com/app-store/submitting)
- **TestFlight:** Apple publishes TestFlight and App Store Connect release notes — [TestFlight release notes](https://developer.apple.com/testflight/release-notes/); [App Store Connect release notes](https://developer.apple.com/app-store-connect/release-notes)
- **TestFlight enforcement (2026, unverified):** A forum report says TestFlight blocked installing a build that did not meet the SDK requirement — [Apple Developer Forums](https://developer.apple.com/forums/thread/814972)
- **Google Play Console (2026):** The target API 36 rule for new apps and updates applies from 31 August 2026, with an extension option to 1 November 2026. Apps below the threshold lose visibility to users on newer Android versions — [Play Console Help](https://support.google.com/googleplay/android-developer/answer/11926878?hl=en); [Android Developers](https://developer.android.com/google/play/requirements/target-sdk)
- **Google Play policy update (July 2026, secondary):** A dev.to post describes a July 2026 policy update with a deadline of 31 August — [dev.to](https://dev.to/mr_manushukla/google-plays-july-2026-policy-update-5-changes-to-ship-before-the-31-august-deadline-3bie); official overview: [Play Console Help: Updated policies](https://support.google.com/googleplay/android-developer/answer/17134731?hl=en)

### Inferences
- Every mobile team needs Google Play Console and App Store Connect/TestFlight regardless of framework. Cross-platform teams usually reach them through fastlane or EAS Submit.

### Gaps
- I found no figures on TestFlight or Play Console usage; there is no survey data for them, since both are effectively required for store distribution.
- I did not check developer-account requirements (Google Play developer verification for sideloading 2026/27, Apple fees).
