# About this fork

This is a modified version of [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin), maintained by
[Kuroizawa](https://github.com/Kuroizawa). It is not an official Pumpkin release.

Based on upstream commit `b8198bc7e32d287be811d7fce8db04f21c05d86d`. Modified in December 2026. The Git history shows every
change with its date and author.

## Changes

- **Anti-xray**: merged from the open pull request
  [Pumpkin-MC/Pumpkin#5312](https://github.com/Pumpkin-MC/Pumpkin/pull/5312) by
  [Q2297045667](https://github.com/Q2297045667), who wrote that code. The original commits are kept.
- **More plugin events**, so that land-claim plugins can protect land:
  - breaking and placing item frames and paintings, and damage to armor stands and framed items
  - trampling farmland, and stepping on pressure plates and tripwires
  - fire from lava, lightning and small fireballs, and lightning strikes
  - growing trees, huge mushrooms and moss, where plugins can also remove single blocks
  - the area push of a mace smash
- **One session per player**: a second login with the same UUID is refused with `duplicate_login`
  until the first session has ended and its player data is saved. Without this, two sessions could
  load the same saved inventory and duplicate items.

## License

Same as upstream: the server is licensed under the [GNU General Public License v3.0](LICENSE)
(GPL-3.0-only), and so are the changes made here to it. `pumpkin-plugin-api` and
`pumpkin-plugin-wit` stay under MIT or Apache-2.0. Third-party notices are in
[assets/NOTICE.md](assets/NOTICE.md). Copyright of the original code stays with its authors.

There is no warranty, see sections 15 and 16 of the license. If you pass on a binary built from
this code, you must also provide its complete source code under the same license.
