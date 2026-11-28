> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

The five daily tests this PR touches, run with `--include-ignored` on Windows at the PR head. All 23 pass (the `slot_rules_tests` and `lending_tests` selectors are whole modules, so they cover more than the five rows):

Head `4623e5f0207067528483e0b128e812add19f839f`, on Windows 11 (Rust 1.100; test resources prepared by main 4a6a5a9960d).

`cargo test --locked --no-fail-fast -p sunrise-gameplay -p sunrise-client --lib -- --include-ignored game::slot_rules_tests:: game::lan_actions::menu_still_valid_tests::a_mod_menu_part_decides_whether_its_menu_stays_open cut_layout::game::server_side::lan_crafting::recipe_check_tests::a_check_answers_and_leaves_the_world_and_the_guest_alone cut_layout::game::server_side::lan_crafting::lending_tests:: cut_layout::game::client_side::native_hooks_client::book_screen::lifecycle_tests::authoritative_custom_book_rebuilds_cached_geometry_without_observe_screen` (exit 0):

```
running 9 tests
test cut_layout::game::server_side::lan_crafting::recipe_check_tests::a_check_answers_and_leaves_the_world_and_the_guest_alone ... ok
test cut_layout::game::server_side::lan_crafting::lending_tests::recipe_checks_and_placement_use_late_sources_and_skip_invalid_answers ... ok
test cut_layout::game::server_side::lan_crafting::lending_tests::menu_links_answers_do_not_reach_a_menu_the_listener_replaced ... ok
test cut_layout::game::server_side::lan_crafting::lending_tests::lent_chest_supplies_transfer_and_placement_and_is_written_back ... ok
test cut_layout::game::server_side::lan_crafting::lending_tests::inventory_menu_does_not_ask_recipe_sources ... ok
test cut_layout::game::server_side::lan_crafting::lending_tests::menu_links_expose_chest_contents_in_the_answering_tick ... ok
test cut_layout::game::server_side::lan_crafting::lending_tests::menu_links_skip_a_furnace_the_mod_names ... ok
test cut_layout::game::server_side::lan_crafting::lending_tests::menu_links_keep_past_sixty_four_and_preserve_order_without_duplicates_or_self ... ok
test cut_layout::game::client_side::native_hooks_client::book_screen::lifecycle_tests::authoritative_custom_book_rebuilds_cached_geometry_without_observe_screen ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 4819 filtered out; finished in 41.90s
running 14 tests
test game::slot_rules_tests::staged_slot_rule_reads_hide_unrepresentable_and_player_stacks ... ok
test game::slot_rules_tests::a_click_asks_the_part_for_each_slot_and_stack_it_consults_in_order ... ok
test game::slot_rules_tests::a_failing_slot_rule_does_not_override_or_disable_the_other_parts ... ok
test game::slot_rules_tests::a_stack_the_parts_cannot_be_asked_about_is_not_placed ... ok
test game::slot_rules_tests::without_a_part_nothing_is_asked_and_the_click_is_the_same ... ok
test game::slot_rules_tests::a_can_equip_part_reads_its_own_armour_slot_without_recursing ... ok
test game::slot_rules_tests::the_answers_are_bounded_to_one_to_ninety_nine_and_the_items_limit ... ok
test game::slot_rules_tests::a_lan_hub_click_asks_the_same_questions_in_the_same_order ... ok
test game::slot_rules_tests::mod_menu_slot_queries_and_clicks_use_the_same_live_pickup_rule ... ok
test game::slot_rules_tests::cached_machine_menu_unhides_linked_slot_when_storage_binds ... ok
test game::slot_rules_tests::quick_move_routes_bound_linked_and_craft_result_slots ... ok
test game::slot_rules_tests::live_slot_queries_read_live_siblings_limits_acting_armor_and_stale_handles ... ok
test game::lan_actions::menu_still_valid_tests::a_mod_menu_part_decides_whether_its_menu_stays_open ... ok
test game::slot_rules_tests::nested_menu_reads_use_base_slot_rules ... ok
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 1032 filtered out; finished in 20.56s
```

If useful, our version of the four rollup fixes is on branch `api/5823-r2-unused` (0c1ef943b878c0c336fd92f5acd0f8724cd68001).
