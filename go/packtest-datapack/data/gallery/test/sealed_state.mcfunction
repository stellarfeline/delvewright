#> The Gallery: environment sealed on boot (spec-0002)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
# time set 108959 -> daytime 12959 (the sole sealing command with a
# vanilla read-back path; gamerules are asserted at compile time).
execute store result score #sealtime_sealed dw.sys run time query daytime
assert score #sealtime_sealed dw.sys matches 12959
# daytime 12959 on day 4 (dayTime 108959): the moon shows new-moon.
execute store result score #sealday_sealed dw.sys run time query day
assert score #sealday_sealed dw.sys matches 4
execute store success score #sealmoon_sealed dw.sys if predicate gallery:moon_new-moon
assert score #sealmoon_sealed dw.sys matches 1
