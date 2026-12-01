scoreboard players set #trig_survey_the_hall dw.sys 1
title @s actionbar {"fallback":"Through the glass, every case in the hall stands in one line.","translate":"delve.gallery.fx.trig.survey-the-hall.0.narrate"}
execute if score #party dw.s_usher_at_the_door matches 1.. run tellraw @s {"fallback":"The usher still keeps the door.","translate":"delve.gallery.fx.trig.survey-the-hall.1.narrate"}
execute if score #party dw.s_copyist_at_the_desk matches 1.. run tellraw @s {"fallback":"The copyist is bent over the desk by the door.","translate":"delve.gallery.fx.trig.survey-the-hall.2.narrate"}
execute if score #party dw.s_villagers_about matches 2.. run tellraw @s {"fallback":"More than one villager waits by the usher's post.","translate":"delve.gallery.fx.trig.survey-the-hall.3.narrate"}
