# Launcher

Super+Space opens the launcher: one search field over grouped results for apps, files, commands and the local model.

It floats `space-7` from the top on `surface-1` with `shadow-overlay` and `blur-overlay`, 600px wide, `radius-lg`, padding `space-3`. The field is 44px on `surface-sunken` with `border-strong` and a 16px query. Group headings are `label` in `ink-subtle`, sentence case. Rows are `dm-row`; the selected row gets `surface-3` and a `border-strong` inset, with its keycap hint on the right.

Space on a data file opens Quick Look. Results that use the local model carry the `warm` icon and say what the model will see ("schema only"). Escape closes; arrow keys move; Enter runs.
