#> The Gallery: every carried place stands in its atmosphere from the first tick
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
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
# area/hall: gallery:atmosphere/frost-hall
scoreboard players set #atm_in0 dw.sys 0
execute if biome 14 70 14 gallery:atmosphere/frost-hall run scoreboard players set #atm_in0 dw.sys 1
assert score #atm_in0 dw.sys matches 1
scoreboard players set #atm_out0 dw.sys 0
execute unless biome 14 94 14 gallery:atmosphere/frost-hall run scoreboard players set #atm_out0 dw.sys 1
assert score #atm_out0 dw.sys matches 1
