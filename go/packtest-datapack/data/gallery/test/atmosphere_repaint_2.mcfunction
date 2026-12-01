#> The Gallery: set-atmosphere at quests /content/triggers/3/effects/1 repaints [22, 64, 19]..[28, 70, 25] with gallery:atmosphere/still-air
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
# before the beat
scoreboard players set #atm_r2_before dw.sys 0
execute if biome 26 66 22 gallery:atmosphere/frost-hall run scoreboard players set #atm_r2_before dw.sys 1
assert score #atm_r2_before dw.sys matches 1
fillbiome 22 64 19 28 70 25 gallery:atmosphere/still-air
# after the beat
scoreboard players set #atm_r2_after dw.sys 0
execute if biome 26 66 22 gallery:atmosphere/still-air run scoreboard players set #atm_r2_after dw.sys 1
assert score #atm_r2_after dw.sys matches 1
scoreboard players set #atm_r2_kept dw.sys 0
execute unless biome 26 46 22 gallery:atmosphere/still-air run scoreboard players set #atm_r2_kept dw.sys 1
assert score #atm_r2_kept dw.sys matches 1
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
