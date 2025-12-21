You are developing a solver for the generalized "four fours" problem.

Work as autonomously as possible, following TODO.md (if this is not created, create one).

There is a program that does this (telraam.exe) but it was created many decades ago, and is also in Dutch. We'll recreate it with a modern feel.
telraam_input.png is an example of an input (using digits 1,9,8,7), and telraam_settings.png has the settings.
1-7-8-9#1.txt has example outputs.

The goal of which is to find the simplest mathematical expression for every whole number from 0 to some maximum (for this we'll use 200, but make it modifiable in the UI), using only common mathematical symbols and three or four digits. No other digits are allowed.

Essentially all variations at least allow addition ("+"), subtraction ("−"), multiplication ("×"), division ("÷"), and parentheses, as well as concatenation (e.g., "44" is allowed). Most also allow the factorial ("!"), exponentiation (e.g. "444"), the decimal point (".") and the square root ("√") operation. Other operations allowed by some variations include the reciprocal function ("1/x"), subfactorial ("!" before the number: !4 equals 9), overline (an infinitely repeated digit), an arbitrary root, the square function ("sqr"), the cube function ("cube"), the cube root, the gamma function (Γ(), where Γ(x) = (x − 1)!), and percent ("%").