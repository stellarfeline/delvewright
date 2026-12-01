execute if score #party dw.o_arrive_at_the_porch matches 1 run return 0
scoreboard players set #party dw.o_arrive_at_the_porch 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/arrive-at-the-porch]"}
spawnpoint @a 517 65 4
data modify storage dw:cp pos set value [517, 65, 4]
scoreboard players set #cp dw.sys 4
stopsound @a ambient minecraft:ambient.cave
stopsound @a * minecraft:entity.warden.heartbeat
stopsound @a record
stopsound @a weather
stopsound @a neutral
stopsound @a voice
function gallery:unleash_the_sleeper
function gallery:vehicle_seat_hall_cart
schedule function gallery:vehicle_reseat_hall_cart 100t replace
function gallery:vehicle_seat_piglets
scoreboard objectives setdisplay sidebar dw.bd.hall_race
function gallery:race_the_march_end
function gallery:mode_the_long_hall_enter
function gallery:check_q_long_hall
