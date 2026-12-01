#> The Gallery: every bark pool cycles deterministically through its own lines
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_castbark
# -- npc `npc/factor` scene 1: 3 line(s) --
# The pool counter is shared runtime state: initialize it.
scoreboard players set #bk_factor_1 dw.sys 0
execute as @a[tag=dw_t_castbark,limit=1] run function gallery:bark_factor_1
assert score #bk_factor_1 dw.sys matches 1
execute as @a[tag=dw_t_castbark,limit=1] run function gallery:bark_factor_1
assert score #bk_factor_1 dw.sys matches 2
execute as @a[tag=dw_t_castbark,limit=1] run function gallery:bark_factor_1
assert score #bk_factor_1 dw.sys matches 3
# One more right-click wraps to the first line — never RNG.
execute as @a[tag=dw_t_castbark,limit=1] run function gallery:bark_factor_1
assert score #bk_factor_1 dw.sys matches 1
# -- npc `npc/marshal` scene 1: 1 line(s) --
# The pool counter is shared runtime state: initialize it.
scoreboard players set #bk_marshal_1 dw.sys 0
execute as @a[tag=dw_t_castbark,limit=1] run function gallery:bark_marshal_1
assert score #bk_marshal_1 dw.sys matches 1
# One more right-click wraps to the first line — never RNG.
execute as @a[tag=dw_t_castbark,limit=1] run function gallery:bark_marshal_1
assert score #bk_marshal_1 dw.sys matches 1
# -- npc `npc/copyist` scene 1: 1 line(s) --
# The pool counter is shared runtime state: initialize it.
scoreboard players set #bk_copyist_1 dw.sys 0
execute as @a[tag=dw_t_castbark,limit=1] run function gallery:bark_copyist_1
assert score #bk_copyist_1 dw.sys matches 1
# One more right-click wraps to the first line — never RNG.
execute as @a[tag=dw_t_castbark,limit=1] run function gallery:bark_copyist_1
assert score #bk_copyist_1 dw.sys matches 1
# -- npc `npc/copyist` scene 2: 1 line(s) --
# The pool counter is shared runtime state: initialize it.
scoreboard players set #bk_copyist_2 dw.sys 0
execute as @a[tag=dw_t_castbark,limit=1] run function gallery:bark_copyist_2
assert score #bk_copyist_2 dw.sys matches 1
# One more right-click wraps to the first line — never RNG.
execute as @a[tag=dw_t_castbark,limit=1] run function gallery:bark_copyist_2
assert score #bk_copyist_2 dw.sys matches 1
