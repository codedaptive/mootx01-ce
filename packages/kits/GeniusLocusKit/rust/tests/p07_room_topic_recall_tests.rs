// codechi:test rit
use crate::attached_corpus::{attached_corpus,register_attached};
use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};
use corpus_kit_providers::room_topic_store::{RoomTopicBuildOptions,RoomTopicBuildReport};
use genius_locus_kit::{EstateCoordinator,EstateHandle};
use genius_locus_kit::signal_read::{SignalReadResult,SignalReadRequest,SignalSelector,SignalKind,SignalScope};
use locus_kit::{adjectives::AdjectiveSensitivity,drawer::Drawer,drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor,OwnerCredentials},filter::Filter,frames::{CaptureFrame,MutationKind},node_store::NodeStore};
use persistence_kit::{Column,StoragePredicate,TypedValue};
use serde::Deserialize;
use std::{collections::{BTreeMap,BTreeSet,HashMap,HashSet},sync::{Arc,atomic::AtomicBool}};
use uuid::Uuid;

const NOW:i64=1_790_000_000_000;
#[derive(Deserialize)] #[serde(rename_all="camelCase")]
struct Source {id:String,#[serde(rename="chestID")]chest_id:String,text:String,raw_sensitivity:i64}
#[derive(Deserialize)] #[serde(rename_all="camelCase")]
struct Fixture {room_name:String,query:String,sources:Vec<Source>,excluded_sources:Vec<Source>,
    #[serde(rename="expectedFirstChestID")]expected_first_chest_id:String,reliability_labels:Vec<String>,admitted_vocabulary:Vec<String>,forbidden_labels:Vec<String>,
    rank:usize,max_iterations:usize,seed:u64,minimum_sources:usize,limit:usize}
impl Fixture {fn options(&self)->RoomTopicBuildOptions {RoomTopicBuildOptions {rank:self.rank,max_iterations:self.max_iterations,
    seed:self.seed,minimum_sources:self.minimum_sources,..Default::default()}}}
struct Environment {f:Fixture,kit:EstateCoordinator,handle:EstateHandle,corpus:Arc<CorpusContentEngine>,room_id:String,other_room_id:String,
    chest_ids:HashMap<String,String>,sources:HashMap<String,Drawer>}
fn frame(text:&str,room:&str)->CaptureFrame {
    let mut f=CaptureFrame::new(text,CaptureChannel::Typed,room,LatticeAnchor::udc("000"),"p07-tests","deterministic");
    f.wing=Some("Engineering".into());f
}
fn seed()->Environment {
    let f:Fixture=serde_json::from_str(include_str!("../../Tests/Fixtures/adr032033/P07-room-topics.json")).unwrap();
    let mut kit=EstateCoordinator::new();let store:Arc<dyn DrawerStore>=Arc::new(InMemoryDrawerStore::new(NOW,None).unwrap());
    let handle=kit.open(store,OwnerCredentials::new("p07-topic-tests"),0,100).unwrap();
    let corpus=attached_corpus(&kit,&handle,vec![EmbeddingModelConfig::Deterministic]);
    let mut sources=HashMap::new();
    for source in f.sources.iter().chain(f.excluded_sources.iter()) {
        let mut input=frame(&source.text,&f.room_name);
        input.sensitivity=match source.raw_sensitivity {16=>AdjectiveSensitivity::Elevated,32=>AdjectiveSensitivity::Restricted,48=>AdjectiveSensitivity::Secret,_=>AdjectiveSensitivity::Normal};
        // Topic builds consume verbatim corpus text and source membership, not SSC facts.
        let drawer=kit.estate_for(&handle).unwrap().capture(input,NOW).unwrap();
        assert!(corpus.index_content(&drawer.id,NOW).unwrap(),"captured source {} must index",source.id);sources.insert(source.id.clone(),drawer);
    }
    let room_uuid=Uuid::parse_str(&sources[&f.sources[0].id].parent_node_id).unwrap();
    let estate=kit.estate_for(&handle).unwrap();let nodes=estate.node_store().unwrap();
    let storage=kit.inventory_snapshot_storage(&handle).unwrap();let mut chest_ids=HashMap::new();
    let keys:BTreeSet<_>=f.sources.iter().chain(f.excluded_sources.iter()).map(|s|s.chest_id.clone()).collect();
    for (index,key) in keys.into_iter().enumerate() {
        let name=NodeStore::chest_name(&format!("{}{}","0".repeat(127),index),index>1,0);
        let node=nodes.create_chest(room_uuid,&name,NOW).unwrap();chest_ids.insert(key.clone(),node.id.to_string());
        let ids=f.sources.iter().chain(f.excluded_sources.iter()).filter(|s|s.chest_id==key).map(|s|TypedValue::Text(sources[&s.id].id.clone())).collect();
        storage.row_store().update("drawers",BTreeMap::from([("parent_node_id".into(),TypedValue::Text(node.id.to_string()))]),
            &StoragePredicate::In(Column::new("drawers","id"),ids)).unwrap();
    }
    let mut other=Vec::new();
    for source in &f.sources[f.sources.len()-3..] {
        let drawer=kit.estate_for(&handle).unwrap().capture(frame(&source.text,"Orchard reference"),NOW).unwrap();
        assert!(corpus.index_content(&drawer.id,NOW).unwrap(),"captured source {} must index",drawer.id);other.push(drawer);
    }
    let other_room_id=other[0].parent_node_id.to_lowercase();
    kit.estate_for(&handle).unwrap().rebin_room("Engineering","Orchard reference",NOW).unwrap();
    register_attached(&mut kit,&handle,corpus.clone());
    Environment {f,kit,handle,corpus,room_id:room_uuid.to_string(),other_room_id,chest_ids,sources}
}
fn read(e:&Environment,room:Option<&str>,filter:Filter)->SignalReadResult {
    e.kit.query_signal(&e.handle,SignalReadRequest {query:e.f.query.clone(),signal:SignalSelector {kind:SignalKind::Topic,
        model:"nmf".into(),scope:SignalScope::Room(room.unwrap_or(&e.room_id).into())},mode:"only".into(),filter,limit:e.f.limit,budget:Some(16)},NOW).unwrap()
}
fn build(e:&Environment,room:&str,now:i64)->RoomTopicBuildReport {
    e.kit.rebuild_room_topics(&e.handle,room,now,&e.f.options(),&AtomicBool::new(false)).unwrap()
}

#[test]
fn public_topic_read_has_labels_and_evidence() {
    let mut e=seed();let missing=read(&e,None,Filter::Unconfirmed);
    assert!(missing.items.is_empty() && missing.read_receipt.availability!="available" && missing.read_receipt.generation.is_none());
    let built=build(&e,&e.room_id,NOW);assert!(built.completed);assert_eq!(built.covered,e.f.sources.len());
    let result=read(&e,None,Filter::Unconfirmed);assert_eq!(result.result_kind,"containers");assert_eq!(result.read_receipt.availability,"available");
    assert_eq!(result.read_receipt.resolved_model_id,Some(format!("nmf-v1/{}",e.room_id)));
    assert_eq!(result.read_receipt.representation.as_deref(),Some("nmf-fp32"));assert_eq!(result.read_receipt.generation,built.new_generation);
    assert_eq!(result.read_receipt.fallback,"none");assert_eq!(result.read_receipt.candidate_origin,"selected_signal");
    let first=result.items.first().unwrap();assert_eq!(first.id.to_lowercase(),e.chest_ids[&e.f.expected_first_chest_id]);
    let labels=&first.topic.as_ref().unwrap().labels;
    assert!(e.f.reliability_labels.iter().any(|x|labels.contains(x)));
    assert!(!labels.iter().any(|x|["orchard","fruit","soil"].contains(&x.as_str())),"labels must describe this chest, not every room topic");
    let allowed:HashSet<_>=e.f.sources.iter().map(|s|e.sources[&s.id].id.clone()).collect();
    for item in &result.items {
        let topic=item.topic.as_ref().unwrap();assert_eq!(Some(&topic.topic_space),result.read_receipt.generation.as_ref());
        assert!(topic.labels.iter().all(|label|e.f.admitted_vocabulary.contains(label) && !e.f.forbidden_labels.contains(label)));
        assert!(topic.member_source_ids.iter().all(|id|allowed.contains(id)));
        let evidence=&item.container.as_ref().unwrap().representative_sources;assert!(!evidence.is_empty());
        for row in evidence {
            assert!(allowed.contains(&row.id));let original=e.sources.values().find(|s|s.id==row.id).unwrap();assert_eq!(row.content,original.content);
            let current=e.kit.get_drawers(&e.handle,&[&row.id]).unwrap();assert_eq!(current[0].parent_node_id.to_lowercase(),item.id.to_lowercase());
        }
    }
    let bounded=e.kit.query_room_topics(&e.handle,&e.room_id,&e.f.query,&Filter::ContentMatches("orchard".into()),1,1,Some(1)).unwrap();
    assert!(bounded.items.iter().all(|i|i.id.to_lowercase()!=e.chest_ids[&e.f.expected_first_chest_id]));
    assert!(bounded.items.iter().all(|i|i.container.as_ref().unwrap().representative_sources.len()==1));
    let denied=read(&e,None,Filter::InWing("Unrelated wing".into()));assert!(denied.items.is_empty());assert_eq!(denied.read_receipt.generation,built.new_generation);
    e.kit.close(&e.handle).unwrap();
}

#[test]
fn lifecycle_invalidates_room_without_contaminating_sibling() {
    let mut e=seed();build(&e,&e.room_id,NOW);let other=build(&e,&e.other_room_id,NOW);assert!(other.completed);
    e.kit.mutate_at(&e.handle,&e.sources["reliability-a"].id,MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted),None,NOW).unwrap();
    let private=read(&e,None,Filter::Unconfirmed);assert!(private.items.is_empty() && private.read_receipt.availability!="available" && private.read_receipt.generation.is_none());
    assert_eq!(read(&e,Some(&e.other_room_id),Filter::Unconfirmed).read_receipt.generation,other.new_generation);
    build(&e,&e.room_id,NOW+1000);
    e.kit.expunge(&e.handle,&e.sources["reliability-b"].id,"P07 deletion",true,NOW+2000, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false).unwrap();
    let deleted=read(&e,None,Filter::Unconfirmed);assert!(deleted.items.is_empty() && deleted.read_receipt.availability!="available");
    build(&e,&e.room_id,NOW+2000);
    e.kit.estate_for(&e.handle).unwrap().rebin_room("Engineering",&e.f.room_name,NOW+3000).unwrap();
    let rebinned=read(&e,None,Filter::Unconfirmed);assert!(rebinned.items.is_empty() && rebinned.read_receipt.availability!="available");
    assert_eq!(read(&e,Some(&e.other_room_id),Filter::Unconfirmed).read_receipt.generation,other.new_generation);
    e.kit.close(&e.handle).unwrap();
}

#[test]
fn capture_drift_and_floor_are_reported() {
    let mut e=seed();assert!(build(&e,&e.room_id,NOW).completed);
    let extra=e.kit.capture(&e.handle,frame("reliability retry timeout",&e.f.room_name),NOW+1000).unwrap();
    assert!(e.corpus.index_content(&extra.id,NOW+1000).unwrap(),"captured extra drawer must index");
    let drift=read(&e,None,Filter::Unconfirmed);assert!(drift.items.is_empty() && drift.read_receipt.availability!="available" && drift.read_receipt.generation.is_none());
    let lone=e.kit.capture(&e.handle,frame("reliability retry timeout","Below floor"),NOW).unwrap();
    assert!(e.corpus.index_content(&lone.id,NOW).unwrap(),"captured lone drawer must index");let room_id=lone.parent_node_id.to_lowercase();
    e.kit.estate_for(&e.handle).unwrap().rebin_room("Engineering","Below floor",NOW).unwrap();
    let under=build(&e,&room_id,NOW);assert!(!under.completed && under.new_generation.is_none());
    let unavailable=read(&e,Some(&room_id),Filter::Unconfirmed);
    assert!(unavailable.items.is_empty() && unavailable.read_receipt.availability!="available" && unavailable.read_receipt.generation.is_none());
    e.kit.close(&e.handle).unwrap();
}
