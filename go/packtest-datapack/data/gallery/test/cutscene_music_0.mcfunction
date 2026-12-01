#> The Gallery: cutscene 0's own music is painted on every cell its camera can be in, and every painted cell holds its original biome after the end, an interrupt and a restart
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
# the music a client plays is client-side: no PackTest observes it; this template reads the biome each painted cell wears
fillbiome 20 92 -8 23 99 -5 gallery:void
fillbiome -12 52 -12 15 91 15 gallery:void
fillbiome -12 52 16 15 91 43 gallery:void
fillbiome 16 52 -12 43 91 15 gallery:void
fillbiome 16 52 16 43 91 43 gallery:void
fillbiome -12 52 -12 15 91 15 gallery:void
fillbiome -12 52 16 15 91 43 gallery:void
fillbiome 16 52 -12 43 91 15 gallery:void
fillbiome 16 52 16 43 91 43 gallery:void
fillbiome 22 64 19 28 70 25 gallery:void
function gallery:atmosphere_bootstrap
# the configuration the forced route reaches it in: 0 repaint(s) before it
scoreboard players set #run_stall_6_2_0002f4de_m02639136 dw.sys 0
# before the cutscene: every painted cell wears its base
scoreboard players set #cm0_b0 dw.sys 0
execute if biome 22 94 -6 gallery:void run scoreboard players set #cm0_b0 dw.sys 1
assert score #cm0_b0 dw.sys matches 1
scoreboard players set #cm0_b1 dw.sys 0
execute if biome 22 98 -6 gallery:void run scoreboard players set #cm0_b1 dw.sys 1
assert score #cm0_b1 dw.sys matches 1
function gallery:cs_paint_stall_6_2_0002f4de_m02639136
# the paint: every painted cell wears its base's variant
scoreboard players set #cm0_v0 dw.sys 0
execute if biome 22 94 -6 gallery:music/02639136/void run scoreboard players set #cm0_v0 dw.sys 1
assert score #cm0_v0 dw.sys matches 1
scoreboard players set #cm0_v1 dw.sys 0
execute if biome 22 98 -6 gallery:music/02639136/void run scoreboard players set #cm0_v1 dw.sys 1
assert score #cm0_v1 dw.sys matches 1
assert score #cs_paint_stall_6_2_0002f4de_m02639136 dw.sys matches 1
function gallery:cs_unpaint_stall_6_2_0002f4de_m02639136
# the end: every painted cell holds its original biome
scoreboard players set #cm0_e0 dw.sys 0
execute if biome 22 94 -6 gallery:void run scoreboard players set #cm0_e0 dw.sys 1
assert score #cm0_e0 dw.sys matches 1
scoreboard players set #cm0_e1 dw.sys 0
execute if biome 22 98 -6 gallery:void run scoreboard players set #cm0_e1 dw.sys 1
assert score #cm0_e1 dw.sys matches 1
assert score #cs_paint_stall_6_2_0002f4de_m02639136 dw.sys matches 0
function gallery:cs_paint_stall_6_2_0002f4de_m02639136
scoreboard players set #run_stall_6_2_0002f4de_m02639136 dw.sys 0
function gallery:cs_unpaint_tick
# the interrupt: the tick restores a paint its cutscene left
scoreboard players set #cm0_i0 dw.sys 0
execute if biome 22 94 -6 gallery:void run scoreboard players set #cm0_i0 dw.sys 1
assert score #cm0_i0 dw.sys matches 1
scoreboard players set #cm0_i1 dw.sys 0
execute if biome 22 98 -6 gallery:void run scoreboard players set #cm0_i1 dw.sys 1
assert score #cm0_i1 dw.sys matches 1
assert score #cs_paint_stall_6_2_0002f4de_m02639136 dw.sys matches 0
function gallery:cs_paint_stall_6_2_0002f4de_m02639136
# the restart: chunks saved painted, scores saved from before the cutscene
scoreboard players set #cs_paint_stall_6_2_0002f4de_m02639136 dw.sys 0
scoreboard players set #run_stall_6_2_0002f4de_m02639136 dw.sys 0
function gallery:load
assert score #cs_paint_stall_6_2_0002f4de_m02639136 dw.sys matches 1
function gallery:cs_unpaint_tick
scoreboard players set #cm0_r0 dw.sys 0
execute if biome 22 94 -6 gallery:void run scoreboard players set #cm0_r0 dw.sys 1
assert score #cm0_r0 dw.sys matches 1
scoreboard players set #cm0_r1 dw.sys 0
execute if biome 22 98 -6 gallery:void run scoreboard players set #cm0_r1 dw.sys 1
assert score #cm0_r1 dw.sys matches 1
assert score #cs_paint_stall_6_2_0002f4de_m02639136 dw.sys matches 0
fillbiome 20 92 -8 23 99 -5 gallery:void
fillbiome -12 52 -12 15 91 15 gallery:void
fillbiome -12 52 16 15 91 43 gallery:void
fillbiome 16 52 -12 43 91 15 gallery:void
fillbiome 16 52 16 43 91 43 gallery:void
fillbiome -12 52 -12 15 91 15 gallery:void
fillbiome -12 52 16 15 91 43 gallery:void
fillbiome 16 52 -12 43 91 15 gallery:void
fillbiome 16 52 16 43 91 43 gallery:void
fillbiome 22 64 19 28 70 25 gallery:void
function gallery:atmosphere_bootstrap
