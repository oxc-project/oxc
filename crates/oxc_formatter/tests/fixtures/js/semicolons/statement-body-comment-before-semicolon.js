// DIVERGENCES.md#statement-body-comment-before-semicolon
if (a) b() // c
;[c].d()
while (a) b() // c
;[c].d()
if (x) y; else b() // c
;[c].d()
function q() { if (a) return // c
;[c].d() }
if (a) b() // c
; else d()
do b() // c
; while (x)
for (;;) var x = 1 // c
;[c].d()
if (a) while (b) c() // c
;[c].d()
if (a) throw x // c
;[c].d()
if (a) b() /* e */ // c
;[c].d()
if (a) (b()) // c
;[d]
if (a) x = (b) // c
;
while (a) var x = (1) // c
;
if (a) (b(  1  )) // prettier-ignore
;
for (;;) continue // c
;
for (;;) break // c
;
x: for (;;) continue x // c
;
for (;;) debugger // c
;
