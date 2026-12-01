#> The Gallery: AND-join `obj/look-into-the-well` divides across 2 players (spec-0018)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
dummy dwj0p1 spawn
scoreboard players set #party dw.qa_the_reliquary 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_look_into_the_well 0
scoreboard players set #party dw.o_look_in_the_east_bay 0
scoreboard players set #party dw.f_count_reached 1
scoreboard players set #party dw.o_look_in_the_west_bay 0
scoreboard players set #pj_look_into_the_well dw.sys 0
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 if score #party dw.o_look_in_the_west_bay matches 1 unless score #party dw.o_look_into_the_well matches 1 run scoreboard players set #pj_look_into_the_well dw.sys 1
assert score #pj_look_into_the_well dw.sys matches 0
execute as @s run function gallery:complete_o_look_in_the_east_bay
assert score #party dw.o_look_in_the_east_bay matches 1
scoreboard players set #pj_look_into_the_well dw.sys 0
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 if score #party dw.o_look_in_the_west_bay matches 1 unless score #party dw.o_look_into_the_well matches 1 run scoreboard players set #pj_look_into_the_well dw.sys 1
assert score #pj_look_into_the_well dw.sys matches 0
execute as @a[name=dwj0p1,limit=1] run function gallery:complete_o_look_in_the_west_bay
assert score #party dw.o_look_in_the_west_bay matches 1
scoreboard players set #pj_look_into_the_well dw.sys 0
execute if score #party dw.qa_the_reliquary matches 1 unless score #party dw.mode matches 1 if score #party dw.o_look_in_the_east_bay matches 1 if score #party dw.o_look_in_the_west_bay matches 1 unless score #party dw.o_look_into_the_well matches 1 run scoreboard players set #pj_look_into_the_well dw.sys 1
assert score #pj_look_into_the_well dw.sys matches 1
execute as @a[name=dwj0p1,limit=1] run function gallery:complete_o_look_into_the_well
assert score #party dw.o_look_into_the_well matches 1
dummy dwj0p1 leave
