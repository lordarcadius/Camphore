# Security policy

## Supported versions

There is no release yet. Until the first one, only the latest commit on `master` gets fixes.

## Report a vulnerability

Report it privately on GitHub. Do not open a public issue or pull request for it.

1. Open the repository on GitHub and go to the **Security and quality** tab.
2. Click **Report a vulnerability**, or use [this link](https://github.com/lordarcadius/Camphore/security/advisories/new). You need a GitHub account.
3. Say what the problem is, how to reproduce it, which version or commit you used, and what an attacker could do with it.

Do not attach private photos or other personal data. Use a made-up file that shows the problem.

## What to report

Camphore has no network permission, so most of the risk is in the files and intents it accepts. Examples:

- A profile, device pack, LUT, archive or imported image that crashes a parser, writes outside its folder or runs code
- A capture intent that reads or writes something the calling app should not reach
- Access to photos or settings from the lock screen
- Location or other private metadata in an output after the user turned it off
- Memory errors in native code
- A dependency with a known vulnerability that affects Camphore

Wrong colors, crashes with no security effect and feature ideas are normal [issues](https://github.com/lordarcadius/Camphore/issues).

## What happens next

1. The maintainer confirms the problem with you in the private report, or explains why it is not one.
2. The fix is made in private when a public one would put users at risk.
3. The fix is released, and an advisory is published with it. You are credited unless you ask not to be.

Please keep the details private until the advisory is out.
