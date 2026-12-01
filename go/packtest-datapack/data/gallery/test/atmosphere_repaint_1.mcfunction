#> The Gallery: set-atmosphere at quests /content/quests/1/on_objective_complete/obj/answer-the-marshal/2 repaints [-12, 52, -12]..[43, 91, 43] with gallery:atmosphere/the-reckoning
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
scoreboard players set #atm_r1_before dw.sys 0
execute if biome 14 70 14 gallery:atmosphere/frost-hall run scoreboard players set #atm_r1_before dw.sys 1
assert score #atm_r1_before dw.sys matches 1
fillbiome -12 52 -12 15 91 15 gallery:atmosphere/the-reckoning
fillbiome -12 52 16 15 91 43 gallery:atmosphere/the-reckoning
fillbiome 16 52 -12 43 91 15 gallery:atmosphere/the-reckoning
fillbiome 16 52 16 43 91 43 gallery:atmosphere/the-reckoning
# after the beat
scoreboard players set #atm_r1_after dw.sys 0
execute if biome 14 70 14 gallery:atmosphere/the-reckoning run scoreboard players set #atm_r1_after dw.sys 1
assert score #atm_r1_after dw.sys matches 1
scoreboard players set #atm_r1_kept dw.sys 0
execute unless biome 14 94 14 gallery:atmosphere/the-reckoning run scoreboard players set #atm_r1_kept dw.sys 1
assert score #atm_r1_kept dw.sys matches 1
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
