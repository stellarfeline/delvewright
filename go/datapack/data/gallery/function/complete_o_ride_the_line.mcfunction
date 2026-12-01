execute if score #party dw.o_ride_the_line matches 1 run return 0
scoreboard players set #party dw.o_ride_the_line 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/ride-the-line]"}
function gallery:check_q_long_hall
