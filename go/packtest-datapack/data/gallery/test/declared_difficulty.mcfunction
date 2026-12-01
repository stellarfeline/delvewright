#> The Gallery: the world runs at the declared difficulty `normal`
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
# Bare `/difficulty` is the query form: it returns Difficulty#getId()
# (peaceful 0 / easy 1 / normal 2 / hard 3).
execute store result score #difficulty dw.sys run difficulty
assert score #difficulty dw.sys matches 2
