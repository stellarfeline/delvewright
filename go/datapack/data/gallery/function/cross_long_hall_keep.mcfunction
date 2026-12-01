execute if score @s dw.tpp matches 1 run data modify storage dw:cs tpp.pos set value [517.5d, 65d, 4.5d]
execute if score @s dw.tpp matches 2 run data modify storage dw:cs tpp.pos set value [516.5d, 65d, 4.5d]
execute if score @s dw.tpp matches 3 run data modify storage dw:cs tpp.pos set value [517.5d, 65d, 3.5d]
execute if score @s dw.tpp matches 4.. run data modify storage dw:cs tpp.pos set value [517.5d, 65d, 5.5d]
execute store result storage dw:cs tpp.id int 1 run scoreboard players get @s dw.cs_id
function gallery:tpp_keep with storage dw:cs tpp
