use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Deserialize;
use serde_json::json;

use crate::models::Agenda;

#[derive(Deserialize)]
pub struct SlugParam {
    pub slug: String,
}

pub async fn index() -> laravel::Result<Page> {
    Agenda::seed_defaults_if_empty().await?;

    let now: Timestamp = laravel::now().into();
    let mut raw = Agenda::query()
        .filter(Agenda::deleted_at.is_null() & Agenda::is_published.eq(true))
        .order_by(Agenda::start_at.asc())
        .get()
        .await?;

    // Urutan timeline cerdas: Sedang Berjalan -> Akan Datang (terdekat dulu) -> Selesai (terbaru dulu)
    raw.sort_by(|a, b| {
        let rank = |ag: &Agenda| match ag.status_at(now) {
            "ongoing" => 0_u8,
            "upcoming" => 1_u8,
            _ => 2_u8,
        };
        let ra = rank(a);
        let rb = rank(b);
        if ra != rb {
            return ra.cmp(&rb);
        }
        if ra == 2 {
            b.start_at.cmp(&a.start_at)
        } else {
            a.start_at.cmp(&b.start_at)
        }
    });

    let agendas: Vec<serde_json::Value> = raw.iter().map(|a| serialize_agenda(a, now)).collect();

    Ok(inertia::render(
        "Public/Agendas/Index",
        props! {
            agendas,
        },
    ))
}

pub async fn show(Params(params): Params<SlugParam>) -> laravel::Result<Page> {
    let Some(agenda) = Agenda::query()
        .filter(
            Agenda::slug.eq(&params.slug)
                & Agenda::deleted_at.is_null()
                & Agenda::is_published.eq(true),
        )
        .first()
        .await?
    else {
        laravel::abort!(404);
    };

    let now: Timestamp = laravel::now().into();

    let others_raw = Agenda::query()
        .filter(
            Agenda::id.ne(agenda.id)
                & Agenda::deleted_at.is_null()
                & Agenda::is_published.eq(true),
        )
        .order_by(Agenda::start_at.desc())
        .limit(5)
        .get()
        .await?;

    let other_agendas: Vec<serde_json::Value> = others_raw
        .iter()
        .map(|a| serialize_agenda(a, now))
        .collect();

    let agenda_json = serialize_agenda(&agenda, now);

    Ok(inertia::render(
        "Public/Agendas/Show",
        props! {
            agenda => agenda_json,
            otherAgendas => other_agendas,
        },
    ))
}

fn serialize_agenda(a: &Agenda, now: Timestamp) -> serde_json::Value {
    json!({
        "id": a.id,
        "title": a.title,
        "slug": a.slug,
        "category": a.category,
        "organizer": a.organizer,
        "location": a.location,
        "maps_url": a.maps_url,
        "summary": a.summary,
        "description": a.description,
        "start_at": a.start_at,
        "end_at": a.end_at,
        "status": a.status_at(now),
    })
}
