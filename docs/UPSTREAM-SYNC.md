# Upstream auto-sync — MDM থেকে অটোমেটিক আপডেট

## বাংলায় সহজ করে

XTM হলো Mister Download Manager (MDM)-এর fork। ওরা GitHub-এ আপডেট দিলে
সেটা যেন হাত না লাগিয়ে আমাদের repo-তে চলে আসে, শুধু আমাদের নাম/লোগো
ঠিক থাকে — তার জন্য এই ব্যবস্থা:

1. **প্রতিদিন সকাল ৯:১৭-তে** (বাংলাদেশ সময়) GitHub Actions নিজে থেকে
   MDM-এর GitHub থেকে নতুন code আছে কিনা দেখে। চাইলে Actions ট্যাব থেকে
   হাতে চালানোও যায় (workflow_dispatch)।
2. নতুন কিছু না থাকলে কিছুই করে না।
3. নতুন code থাকলে আলাদা `sync/upstream-...` branch-এ merge করে।
   আমাদের নাম, শিয়াল লোগো, `xtm.exe` জাতীয় ফাইলের নাম আর Velopack
   updater আমাদের নিজের commit-এ আলাদা রাখা, তাই সাধারণ merge-এ ওগুলো
   ঠিক থেকে যায়। README/banner-এর মতো শুধু আমাদের ফাইলগুলো
   `.gitattributes`-এ `merge=ours` দিয়ে সুরক্ষিত।
4. তারপর branding check script যাচাই করে নাম/লোগো/updater সত্যিই ঠিক
   আছে কিনা, আর `cargo check` দিয়ে build পরীক্ষা করে।
5. সব ঠিক থাকলে একটা **Pull Request** খোলে। তুমি (বা আমি) দেখে merge
   করলেই আপডেট main-এ চলে যায়। এটাই নিরাপদ default।
6. **Conflict হলে** (ওরা আর আমরা একই জায়গা বদলে ফেললে) merge থামিয়ে
   দেয়, একটা Issue খুলে জানিয়ে দেয় কোন ফাইলে সমস্যা। জোর করে কিছু
   overwrite করে না, branding নষ্ট করে না।

### সৎ কথা: ১০০% হাত-ছাড়া চিরদিন সম্ভব না

বেশিরভাগ আপডেট নিজে নিজে আসবে, কিন্তু মাঝে মাঝে মানুষ লাগবেই:

- Merge conflict হলে হাতে মেলাতে হবে।
- ওরা বড় কিছু বদলে ফেললে (breaking change) আমাদের branding/updater
  ভাঙতে পারে — script তখন fail করে জানিয়ে দেবে, চুপচাপ ভুল জিনিস
  পাঠাবে না।
- ওদের নতুন feature-এ MDM নামের লেখা থাকলে সেটা XTM নামে বদলাতে
  মানুষের চোখ লাগবে (script সতর্ক করে দেবে)।
- User-দের কাছে update পাঠানো (release) আপাতত অনুমতি নিয়ে করা ভালো।

### প্রথমবার যা লাগবে (একবারই)

- Muse GitHub App-কে `xtremecorporation/XTM` repo-তে access দেওয়া
  (এখনো বাকি — এটা ছাড়া push হবে না)।
- Repo Settings → Actions → General → Workflow permissions:
  "Read and write" + Actions-কে Pull Request খুলতে দেওয়া।
- কোনো paid service লাগবে না: public repo-তে GitHub Actions free,
  কোনো secret-ও লাগবে না (built-in token-ই যথেষ্ট)।

### Auto-merge + auto-release চাইলে

Workflow হাতে চালানোর সময় `auto_merge=true` দিলে, merge + branding +
build সব pass করলেই PR নিজে merge হয়ে যাবে। কয়েকবার sync ঠিকমতো
হওয়ার পর এটা চালু করা নিরাপদ। Release (Windows build + Velopack pack +
GitHub Release = user-দের update feed) আলাদা ধাপ হিসেবে রাখা হয়েছে;
ওটা অটো করতে চাইলে পরে আলাদা workflow যোগ করা যাবে, তখন user-রা
app-এর ভেতরেই update prompt পাবে।

---

## In English

XTM is a fork of Mister Download Manager (MDM) by Ahmed Nefzaoui
(GPL-3.0-or-later). `.github/workflows/upstream-sync.yml` keeps XTM current
with upstream without manual work in the common case:

1. Runs daily (03:17 UTC) and on manual dispatch.
2. Fetches `anefzaoui/misterdownloadmanager`; exits quietly if already merged.
3. Merges upstream into a `sync/upstream-*` branch. XTM branding (name, fox
   logo, `xtm*.exe` names, Velopack updater in
   `crates/app/src/xtm_update.rs`) lives in our own commits, so it survives a
   normal merge; purely-XTM files are protected by `merge=ours` in
   `.gitattributes`.
4. `.github/branding/apply-branding.sh` verifies the branding markers and
   fails loudly if upstream changed something branding depends on.
5. `cargo check --workspace` runs; a Pull Request is opened for review
   (safe default).
6. On merge conflict the merge is aborted, an Issue lists the conflicted
   files, and the run fails. Branding is never force-overwritten.

**Honest limit:** 100% hands-off forever is not guaranteed. Conflicts,
breaking upstream changes, and new upstream UI strings carrying the MDM name
need human review — the automation surfaces these instead of shipping them
silently.

**One-time setup:** grant the Muse GitHub App access to
`xtremecorporation/XTM`; in repo Settings → Actions → General set workflow
permissions to read/write and allow Actions to create PRs. No paid services
(public-repo Actions are free) and no secrets (built-in `GITHUB_TOKEN`).

**Auto-merge/release option:** dispatch manually with `auto_merge=true` to
merge the PR automatically when merge + branding + build all pass. Release
publishing (Windows build, Velopack pack, GitHub Release as the update feed)
is intentionally a separate, approved step for now.
