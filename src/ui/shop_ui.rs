//! Mouse-driven black-market catalog overlay.

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::core::{CameraFx, PlaySfx, Vitals};
use crate::director::FloorState;
use crate::progression::{Upgrades, Wallet};
use crate::shop::{buy_good, ShopGood};
use crate::weapons::{Arsenal, GrenadeLoadout};

use super::style::{
    button_chrome, hud_panel, just_clicked, label, BtnTone, AMBER, CYAN, GREEN, MUTED,
};

#[derive(Component)]
pub struct ShopUiRoot;

#[derive(Component)]
pub(super) struct ShopList;

#[derive(Component, Clone, Copy)]
pub(super) struct ShopBuyBtn(Entity);

#[derive(Component)]
pub(super) struct ShopWalletText;

pub fn shop_ui_sync(
    mut commands: Commands,
    floor: Res<FloorState>,
    wallet: Res<Wallet>,
    goods: Query<(Entity, &ShopGood)>,
    root: Query<Entity, With<ShopUiRoot>>,
    list: Query<Entity, With<ShopList>>,
    mut last: Local<Vec<Entity>>,
) {
    if !floor.is_shop {
        for e in &root {
            commands.entity(e).despawn();
        }
        last.clear();
        return;
    }

    let mut ids: Vec<Entity> = goods.iter().map(|(e, _)| e).collect();
    ids.sort_by_key(|e| e.to_bits());
    let changed = ids != *last;

    if root.is_empty() {
        spawn_shop_root(&mut commands, wallet.coins);
        *last = Vec::new();
    }

    if !changed && !list.is_empty() {
        return;
    }
    *last = ids;

    if let Ok(list_e) = list.single() {
        commands.entity(list_e).despawn_related::<Children>();
        let stock: Vec<(Entity, String, u32)> = goods
            .iter()
            .map(|(e, g)| (e, g.offer.label(), g.cost))
            .collect();
        commands.entity(list_e).with_children(|list| {
            if stock.is_empty() {
                list.spawn(label("STOCK CLEARED - HEAD TO EXIT", 14.0, MUTED));
                return;
            }
            for (entity, name, cost) in stock {
                list.spawn((
                    button_chrome(BtnTone::Primary),
                    ShopBuyBtn(entity),
                    Node {
                        width: Val::Percent(100.0),
                        min_height: Val::Px(52.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        column_gap: Val::Px(10.0),
                        ..default()
                    },
                ))
                .with_children(|row| {
                    row.spawn((
                        label(name, 15.0, GREEN),
                        Node {
                            flex_grow: 1.0,
                            ..default()
                        },
                    ));
                    row.spawn(label(format!("{cost}c"), 16.0, AMBER));
                    row.spawn(label("BUY", 14.0, CYAN));
                });
            }
        });
    }
}

fn spawn_shop_root(commands: &mut Commands, coins: u32) {
    commands
        .spawn((
            hud_panel(Node {
                position_type: PositionType::Absolute,
                right: Val::Px(14.0),
                top: Val::Percent(22.0),
                width: Val::Px(320.0),
                max_height: Val::Percent(58.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(12.0)),
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            }),
            ShopUiRoot,
        ))
        .with_children(|p| {
            p.spawn(label("BLACK MARKET TERMINAL", 14.0, AMBER));
            p.spawn((
                label(format!("WALLET  {coins}c"), 13.0, CYAN),
                ShopWalletText,
            ));
            p.spawn(label("click an item to purchase", 11.0, MUTED));
            p.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ShopList,
            ));
        });
}

pub fn shop_wallet_text(wallet: Res<Wallet>, mut q: Query<&mut Text, With<ShopWalletText>>) {
    let next = format!("WALLET  {}c", wallet.coins);
    for mut t in &mut q {
        if t.0 != next {
            t.0 = next.clone();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn shop_ui_buy(
    mut commands: Commands,
    mut fx: ResMut<crate::fx::FxPool>,
    assets: Res<GameAssets>,
    mut upgrades: ResMut<Upgrades>,
    mut wallet: ResMut<Wallet>,
    mut vitals: ResMut<Vitals>,
    mut arsenal: ResMut<Arsenal>,
    mut nades: ResMut<GrenadeLoadout>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    buttons: Query<(&Interaction, &ShopBuyBtn), Changed<Interaction>>,
    goods: Query<(&ShopGood, &Transform)>,
) {
    for (interaction, btn) in &buttons {
        if !just_clicked(interaction) {
            continue;
        }
        let Ok((good, tf)) = goods.get(btn.0) else {
            continue;
        };
        // Copy needed fields before mutable borrows via buy_good.
        let good_copy = ShopGood {
            offer: good.offer,
            cost: good.cost,
        };
        let pos = tf.translation;
        let entity = btn.0;
        buy_good(
            &mut commands,
            &mut fx,
            &assets,
            entity,
            &good_copy,
            pos,
            &mut upgrades,
            &mut wallet,
            &mut vitals,
            &mut arsenal,
            &mut nades,
            &mut cam_fx,
            &mut sfx,
        );
    }
}
