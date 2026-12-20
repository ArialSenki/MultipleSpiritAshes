use std::{
    collections::HashMap,
    ptr,
    sync::{LazyLock, Mutex},
};

use eldenring::{
    cs::{
        BuddyParam, CSFeManImp, ChrFriendTagEntry, FieldInsHandle, FrontEndViewValues, NpcParam,
        SoloParamRepository, SummonBuddyManager, TagHudData, WorldChrMan,
    },
    fd4::FD4TaskData,
};
use fromsoftware_shared::FromStatic;

const VISIBLE_FRIEND_TAG_ROWS: usize = 6;
const BOSS_NAME_RESOLVERS: usize = 3;
const NAME_RESOLVE_TIMEOUT_FRAMES: u64 = 180;
const OWNED_ROLE_MARKER: &str = " ";

static HUD_STATE: LazyLock<Mutex<HudState>> = LazyLock::new(|| Mutex::new(HudState::default()));

#[derive(Default)]
struct HudState {
    frame: u64,
    localized_names: HashMap<i32, String>,
    name_resolvers: [Option<NameResolver>; BOSS_NAME_RESOLVERS],
    owned_rows: [Option<OwnedRow>; VISIBLE_FRIEND_TAG_ROWS],
    last_status: String,
}

#[derive(Clone, Copy)]
struct NameResolver {
    name_id: i32,
    previous_fmg_id: i32,
    requested_at_frame: u64,
}

struct OwnedRow {
    handle: FieldInsHandle,
    name: String,
}

struct AshHudMember {
    npc_param_id: i32,
    npc_name_id: i32,
    name_id_source: &'static str,
    handle: FieldInsHandle,
    hp: u32,
    max_hp: u32,
    max_uncapped_hp: u32,
    team_type: u8,
}

struct AshHudGroup {
    effect: i32,
    members: Vec<AshHudMember>,
}

impl AshHudGroup {
    fn new(effect: i32) -> Self {
        Self {
            effect,
            members: Vec::new(),
        }
    }
}

pub(crate) fn independent_ash_hud_task(_: &FD4TaskData) {
    if !super::is_enabled() {
        return;
    }

    let groups = collect_live_ash_groups();
    let Ok(fe_manager) = (unsafe { CSFeManImp::instance_mut() }) else {
        return;
    };
    let fe_manager_ptr = fe_manager as *mut CSFeManImp;
    let values_ptr = unsafe {
        (*fe_manager_ptr)
            .front_end_view
            .as_ref()
            .front_end_view_values
            .as_ptr()
    };
    if values_ptr.is_null() {
        return;
    }

    let Ok(mut state) = HUD_STATE.lock() else {
        return;
    };
    state.frame = state.frame.saturating_add(1);
    clear_owned_rows(fe_manager_ptr, values_ptr, &mut state);

    let Some(groups) = groups else {
        release_name_resolvers(fe_manager_ptr, values_ptr, &mut state);
        unsafe {
            (*values_ptr).summoned_spirit_ash_count = 0;
        }
        update_status(&mut state, "inactive:world_manager_unavailable".to_owned());
        return;
    };

    let member_count = groups
        .iter()
        .map(|group| group.members.len())
        .sum::<usize>();
    if member_count == 0 {
        release_name_resolvers(fe_manager_ptr, values_ptr, &mut state);
        unsafe {
            (*values_ptr).summoned_spirit_ash_count = 0;
        }
        update_status(&mut state, "inactive:no_living_ashes".to_owned());
        return;
    }

    resolve_member_names(fe_manager_ptr, values_ptr, &groups, &mut state);

    let free_rows = unsafe {
        (0..VISIBLE_FRIEND_TAG_ROWS)
            .filter(|index| {
                (*fe_manager_ptr).friendly_chr_tag_displays[*index]
                    .field_ins_handle
                    .is_empty()
            })
            .collect::<Vec<_>>()
    };
    let available_rows = free_rows.len();
    let display_count = member_count.min(available_rows);
    let members = groups
        .iter()
        .flat_map(|group| group.members.iter())
        .collect::<Vec<_>>();

    let mut new_owned_rows: [Option<OwnedRow>; VISIBLE_FRIEND_TAG_ROWS] =
        std::array::from_fn(|_| None);
    for (member, slot) in members
        .iter()
        .zip(free_rows.into_iter())
        .take(display_count)
    {
        let name = state
            .localized_names
            .get(&member.npc_name_id)
            .map(String::as_str)
            .unwrap_or("Spirit");
        let source_tag = unsafe { &mut (*fe_manager_ptr).friendly_chr_tag_displays[slot] };
        let output_tag = unsafe { &mut (*values_ptr).friendly_chr_tag_data[slot] };
        if !write_friend_tag(source_tag, member, name)
            || !write_member_tag(output_tag, member, name)
        {
            update_status(
                &mut state,
                format!("inactive:tag_string_write_failed:slot={slot}"),
            );
            clear_rows_by_owner(fe_manager_ptr, values_ptr, &mut new_owned_rows);
            return;
        }
        new_owned_rows[slot] = Some(OwnedRow {
            handle: member.handle,
            name: name.to_owned(),
        });
    }

    unsafe {
        (*values_ptr).summoned_spirit_ash_count = 0;
    }
    state.owned_rows = new_owned_rows;
    let signature = groups
        .iter()
        .map(|group| format!("{}:{}", group.effect, group.members.len()))
        .collect::<Vec<_>>()
        .join(",");
    let status = format!(
        "active:groups={signature}:members={member_count}:shown={display_count}:source=friendly_entries+scaleform"
    );
    if state.last_status != status {
        super::log_line(format_args!("spirit ash HUD: {status}"));
        for (group, member) in groups
            .iter()
            .flat_map(|group| group.members.iter().map(move |member| (group, member)))
            .take(display_count)
        {
            let name = state
                .localized_names
                .get(&member.npc_name_id)
                .map(String::as_str)
                .unwrap_or("Spirit");
            let slot = state.owned_rows.iter().position(|row| {
                row.as_ref()
                    .is_some_and(|owned| owned.handle == member.handle)
            });
            super::log_line(format_args!(
                "spirit ash HUD row: slot={:?} effect={} npc_param_id={} name_id={} name_id_source={} name={} hp={}/{} group_members={}",
                slot,
                group.effect,
                member.npc_param_id,
                member.npc_name_id,
                member.name_id_source,
                name,
                member.hp,
                member.max_uncapped_hp,
                group.members.len()
            ));
        }
        if display_count < member_count {
            super::log_line(format_args!(
                "spirit ash HUD rows limited: live_members={} available_rows={} shown={}",
                member_count, available_rows, display_count
            ));
        }
        state.last_status = status;
    }
}

fn collect_live_ash_groups() -> Option<Vec<AshHudGroup>> {
    let world = unsafe { WorldChrMan::instance_mut().ok()? };
    let manager_address = unsafe {
        ptr::addr_of!(world.summon_buddy_manager)
            .cast::<usize>()
            .read()
    };
    if manager_address == 0 {
        return None;
    }
    let manager = unsafe { &mut *(manager_address as *mut SummonBuddyManager) };

    let mut buddy_to_effect = HashMap::with_capacity(manager.trigger_speffect_to_buddy_map.len());
    for (effect, buddy_param_id) in manager.trigger_speffect_to_buddy_map.iter() {
        if *effect > 0 && *buddy_param_id > 0 {
            buddy_to_effect.entry(*buddy_param_id).or_insert(*effect);
        }
    }

    let repository = unsafe { SoloParamRepository::instance_mut().ok() };
    let mut groups = HashMap::<i32, AshHudGroup>::new();
    for owner_groups in manager.groups.iter() {
        for member in owner_groups.second.iter() {
            if member.is_remote {
                continue;
            }
            let Some(effect) = buddy_to_effect.get(&member.buddy_param_id).copied() else {
                continue;
            };
            let chr = unsafe { member.chr_ins.as_ref() };
            let data = chr.modules.as_ref().data.as_ref();
            if data.max_hp <= 0 && data.hp <= 0 {
                continue;
            }

            let living = data.hp > 0 && !chr.chr_flags1c5.death_flag();
            if !living {
                continue;
            }

            // `chara_init_param_id` is a different param family, not NPC_PARAM_ST.
            // Spirit Ashes can also expose a useful fallback NPC ID on BuddyParam.
            let direct_npc_param_id = chr.npc_param_id;
            let direct_name = if direct_npc_param_id > 0 {
                repository
                    .as_deref()
                    .and_then(|repository| repository.get::<NpcParam>(direct_npc_param_id as u32))
                    .map(|npc| {
                        let name_id = npc.name_id();
                        if name_id > 0 {
                            (name_id, "npc_name_id")
                        } else {
                            let role_name_id = npc.role_name_id();
                            if role_name_id > 0 {
                                (role_name_id, "npc_role_name_id")
                            } else {
                                (0, "none")
                            }
                        }
                    })
                    .unwrap_or((0, "npc_param_missing"))
            } else {
                (0, "npc_param_id_missing")
            };
            let (npc_param_id, npc_name_id, name_id_source) = if direct_name.0 > 0 {
                (direct_npc_param_id, direct_name.0, direct_name.1)
            } else {
                let buddy_npc_param_id = if member.buddy_param_id > 0 {
                    repository
                        .as_deref()
                        .and_then(|repository| {
                            repository.get::<BuddyParam>(member.buddy_param_id as u32)
                        })
                        .map(|buddy| buddy.npc_param_id())
                        .unwrap_or(0)
                } else {
                    0
                };
                let buddy_name = if buddy_npc_param_id > 0 {
                    repository
                        .as_deref()
                        .and_then(|repository| {
                            repository.get::<NpcParam>(buddy_npc_param_id as u32)
                        })
                        .map(|npc| {
                            let name_id = npc.name_id();
                            if name_id > 0 {
                                (name_id, "buddy_npc_name_id")
                            } else {
                                let role_name_id = npc.role_name_id();
                                if role_name_id > 0 {
                                    (role_name_id, "buddy_npc_role_name_id")
                                } else {
                                    (0, "buddy_npc_no_name")
                                }
                            }
                        })
                        .unwrap_or((0, "buddy_npc_param_missing"))
                } else {
                    (0, "buddy_npc_param_id_missing")
                };
                (buddy_npc_param_id, buddy_name.0, buddy_name.1)
            };

            groups
                .entry(effect)
                .or_insert_with(|| AshHudGroup::new(effect))
                .members
                .push(AshHudMember {
                    npc_param_id,
                    npc_name_id,
                    name_id_source,
                    handle: chr.field_ins_handle,
                    hp: data.hp.max(0) as u32,
                    max_hp: data.max_hp.max(0) as u32,
                    max_uncapped_hp: data.max_uncapped_hp.max(data.max_hp).max(0) as u32,
                    team_type: chr.team_type,
                });
        }
    }

    let mut groups = groups
        .into_values()
        .filter(|group| !group.members.is_empty())
        .collect::<Vec<_>>();
    groups.sort_by_key(|group| group.effect);
    Some(groups)
}

fn resolve_member_names(
    fe_manager: *mut CSFeManImp,
    values: *mut FrontEndViewValues,
    groups: &[AshHudGroup],
    state: &mut HudState,
) {
    for slot in 0..BOSS_NAME_RESOLVERS {
        let Some(pending) = state.name_resolvers[slot] else {
            continue;
        };
        let boss_slot_is_free = unsafe {
            (*fe_manager).boss_health_displays[slot]
                .field_ins_handle
                .is_empty()
        };
        if !boss_slot_is_free {
            state.name_resolvers[slot] = None;
            super::log_line(format_args!(
                "spirit ash HUD name resolver released: slot={} reason=game_started_using_boss_slot",
                slot
            ));
            continue;
        }

        if state.frame > pending.requested_at_frame {
            let localized = unsafe {
                format!("{}", (*values).boss_list_tag_data[slot].chr_name)
                    .trim()
                    .to_owned()
            };
            if valid_localized_name(&localized) {
                state
                    .localized_names
                    .insert(pending.name_id, localized.clone());
                restore_name_resolver(fe_manager, values, slot, pending);
                state.name_resolvers[slot] = None;
                super::log_line(format_args!(
                    "spirit ash HUD name resolved: npc_name_id={} slot={} text={}",
                    pending.name_id, slot, localized
                ));
                continue;
            }
        }

        if state.frame.saturating_sub(pending.requested_at_frame) >= NAME_RESOLVE_TIMEOUT_FRAMES {
            restore_name_resolver(fe_manager, values, slot, pending);
            state.name_resolvers[slot] = None;
            super::log_line(format_args!(
                "spirit ash HUD name unresolved: npc_name_id={} slot={} timeout_frames={}",
                pending.name_id, slot, NAME_RESOLVE_TIMEOUT_FRAMES
            ));
        } else {
            unsafe {
                (*values).boss_list_tag_data[slot].is_visible = false;
            }
        }
    }

    for group in groups {
        for member in &group.members {
            let name_id = member.npc_name_id;
            if name_id <= 0
                || state.localized_names.contains_key(&name_id)
                || state
                    .name_resolvers
                    .iter()
                    .flatten()
                    .any(|resolver| resolver.name_id == name_id)
            {
                continue;
            }

            let resolver_slot = (0..BOSS_NAME_RESOLVERS).find(|slot| {
                state.name_resolvers[*slot].is_none()
                    && unsafe {
                        (*fe_manager).boss_health_displays[*slot]
                            .field_ins_handle
                            .is_empty()
                    }
            });
            let Some(slot) = resolver_slot else {
                return;
            };

            let boss = unsafe { &mut (*fe_manager).boss_health_displays[slot] };
            let previous_fmg_id = boss.fmg_id;
            boss.fmg_id = name_id;
            unsafe {
                let boss_tag = &mut (*values).boss_list_tag_data[slot];
                boss_tag.is_visible = false;
                let _ = set_menu_string(&mut boss_tag.chr_name, "");
            }
            state.name_resolvers[slot] = Some(NameResolver {
                name_id,
                previous_fmg_id,
                requested_at_frame: state.frame,
            });
            super::log_line(format_args!(
                "spirit ash HUD name resolver requested: effect={} npc_name_id={} slot={} previous_fmg_id={}",
                group.effect, name_id, slot, previous_fmg_id
            ));
        }
    }
}

fn release_name_resolvers(
    fe_manager: *mut CSFeManImp,
    values: *mut FrontEndViewValues,
    state: &mut HudState,
) {
    for slot in 0..BOSS_NAME_RESOLVERS {
        if let Some(pending) = state.name_resolvers[slot].take() {
            restore_name_resolver(fe_manager, values, slot, pending);
        }
    }
}

fn restore_name_resolver(
    fe_manager: *mut CSFeManImp,
    values: *mut FrontEndViewValues,
    slot: usize,
    pending: NameResolver,
) {
    unsafe {
        let boss = &mut (*fe_manager).boss_health_displays[slot];
        if boss.field_ins_handle.is_empty() && boss.fmg_id == pending.name_id {
            boss.fmg_id = pending.previous_fmg_id;
        }
        let boss_tag = &mut (*values).boss_list_tag_data[slot];
        boss_tag.is_visible = false;
        boss_tag.is_not_on_screen = false;
    }
}

fn valid_localized_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && !name.chars().all(|character| character.is_ascii_digit())
        && !matches!(name, "???" | "NULL" | "null")
}

fn write_member_tag(tag: &mut TagHudData, member: &AshHudMember, name: &str) -> bool {
    if !set_menu_string(&mut tag.chr_name, name)
        || !set_menu_string(&mut tag.role_string, OWNED_ROLE_MARKER)
    {
        return false;
    }

    // The patched RemotePCTag placements render these as fixed left-side rows.
    // Keep each row visible while marking it offscreen so it is not drawn over
    // the spirit as a world-space nameplate.
    tag.is_visible = true;
    tag.update_position = false;
    tag.is_not_on_screen = true;
    tag.field_ins_handle = member.handle;
    tag.hp = member.hp;
    tag.hp_max_uncapped_difference = member.max_uncapped_hp.saturating_sub(member.max_hp);
    tag.hp_max_uncapped = member.max_uncapped_hp.max(member.max_hp);
    tag.is_down_scaled = false;
    tag.last_damage_taken = 0;
    tag.last_hp_value = member.hp;
    tag.role_name_color = 1;
    tag.has_rune_arc = false;
    true
}

fn write_friend_tag(tag: &mut ChrFriendTagEntry, member: &AshHudMember, name: &str) -> bool {
    if tag.name_string.assign_str(name).is_err()
        || tag.role_string.assign_str(OWNED_ROLE_MARKER).is_err()
    {
        return false;
    }

    // Keep the source entry eligible for the patched offscreen-tag lane; the
    // visible flag is required for its RemotePCTag movie clip to render.
    tag.is_visible = true;
    tag.is_line_of_sight_blocked = false;
    tag.is_not_on_screen = true;
    tag.role_name_color = 1;
    tag.field_ins_handle = member.handle;
    tag.hp_max_uncapped = member.max_uncapped_hp.max(member.max_hp);
    tag.hp = member.hp;
    tag.max_recoverable_hp = 0;
    tag.max_hp = member.max_hp;
    tag.last_damage_time_delta = 0.0;
    tag.voice_chat_state = 0;
    tag.team_type = member.team_type;
    tag.is_down_scaled = false;
    tag.has_rune_arc = false;
    tag.is_debug_summon = false;
    true
}

fn set_menu_string(value: &mut eldenring::cs::MenuString, text: &str) -> bool {
    value.static_string = ptr::null();
    value.allocated_string.assign_str(text).is_ok()
}

fn clear_owned_rows(
    fe_manager: *mut CSFeManImp,
    values: *mut FrontEndViewValues,
    state: &mut HudState,
) {
    clear_rows_by_owner(fe_manager, values, &mut state.owned_rows);
}

fn clear_rows_by_owner(
    fe_manager: *mut CSFeManImp,
    values: *mut FrontEndViewValues,
    owned_rows: &mut [Option<OwnedRow>; VISIBLE_FRIEND_TAG_ROWS],
) {
    for (index, owned) in owned_rows.iter_mut().enumerate() {
        let Some(owned) = owned.take() else {
            continue;
        };
        let source_tag = unsafe { &mut (*fe_manager).friendly_chr_tag_displays[index] };
        if source_tag.field_ins_handle == owned.handle
            && source_tag.is_not_on_screen
            && source_tag
                .role_string
                .to_string()
                .is_ok_and(|s| s == OWNED_ROLE_MARKER)
            && source_tag
                .name_string
                .to_string()
                .is_ok_and(|s| s == owned.name)
        {
            clear_friend_tag(source_tag);
        }

        let output_tag = unsafe { &mut (*values).friendly_chr_tag_data[index] };
        if output_tag.field_ins_handle == owned.handle
            && output_tag.is_not_on_screen
            && format!("{}", output_tag.role_string) == OWNED_ROLE_MARKER
            && format!("{}", output_tag.chr_name).trim() == owned.name
        {
            clear_tag(output_tag);
        }
    }
}

fn clear_friend_tag(tag: &mut ChrFriendTagEntry) {
    tag.is_visible = false;
    tag.is_line_of_sight_blocked = false;
    tag.is_not_on_screen = false;
    unsafe {
        (&mut tag.field_ins_handle as *mut FieldInsHandle)
            .cast::<u32>()
            .write(u32::MAX);
    }
    let _ = tag.name_string.assign_str("");
    let _ = tag.role_string.assign_str("");
    tag.hp_max_uncapped = 0;
    tag.hp = 0;
    tag.max_recoverable_hp = 0;
    tag.max_hp = 0;
    tag.last_damage_time_delta = 0.0;
    tag.voice_chat_state = 0;
    tag.role_name_color = 0;
    tag.is_down_scaled = false;
    tag.has_rune_arc = false;
    tag.is_debug_summon = false;
}

fn clear_tag(tag: &mut TagHudData) {
    tag.is_visible = false;
    tag.update_position = false;
    tag.is_not_on_screen = false;
    unsafe {
        (&mut tag.field_ins_handle as *mut FieldInsHandle)
            .cast::<u32>()
            .write(u32::MAX);
    }
    tag.screen_pos_x = 0;
    tag.screen_pos_y = 0;
    tag.hp = 0;
    tag.hp_max_uncapped_difference = 0;
    tag.hp_max_uncapped = 0;
    let _ = set_menu_string(&mut tag.chr_name, "");
    let _ = set_menu_string(&mut tag.role_string, "");
    tag.is_down_scaled = false;
    tag.last_damage_taken = 0;
    tag.last_hp_value = 0;
    tag.role_name_color = 0;
    tag.has_rune_arc = false;
}

fn update_status(state: &mut HudState, status: String) {
    if state.last_status != status {
        super::log_line(format_args!("spirit ash HUD: {status}"));
        state.last_status = status;
    }
}
