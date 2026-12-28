//! The host world of the message rows: a real in-memory store, the host over the sheet of the module plus its natives, and the stamped
//! asks of a person on a connection.
#![allow(
    dead_code,
    clippy::result_large_err,
    clippy::must_use_candidate,
    clippy::missing_panics_doc,
    clippy::missing_errors_doc
)]

pub mod chat;

use std::sync::Arc;

use fs_kernel_interfaces::module::{
    Actor, Applied, Caller, CommandFacts, Context, Declaration, Refusal,
};
use fs_kernel_interfaces::object::{Command, CommandKey, KindName, Stamped};
use fs_kernel_rights::RightsCatalog;
use fs_kernel_types::{BasicValue as _, CheckedName as _, PersonArt, PersonRef, Reference, Utc};
use fs_messages_natives::{
    Answer, ConversationList, Guard, Kinds, Limits, PairGuard, Search, Thread, handlers,
};
use fs_object_host::{
    HostRights, HostUnit, JsonSheet, Natives, NoGroups, ObjectHost, PartKinds, SheetSource as _,
    facts_of, shipped_words,
};
use fs_objects::{By, Envelope, ObjectId, Store as _, StoredObject, TursoStore};
use fs_record_words::{RecordUnit as _, Stored};
use fs_rpc::handled::Parts;

static TICK: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

pub const COMMANDS: &str = fs_messages_natives::COMMANDS;
pub const FORMS: &str = include_str!("../../../../catalog/forms.json");

pub fn person(id: ObjectId) -> PersonRef {
    PersonRef {
        id: Reference::parse(&format!("urn:uuid:{id}")).unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

pub fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
}

/// A guard of the pairs that allows everybody except the persons named: the ones who blocked the caller and the ones the caller blocked.
#[derive(Default)]
pub struct FakeGuard {
    pub blocked_you: std::sync::Mutex<Vec<String>>,
    pub you_blocked: std::sync::Mutex<Vec<String>>,
    pub asked: std::sync::Mutex<Vec<usize>>,
}

#[async_trait::async_trait]
impl PairGuard for FakeGuard {
    async fn check(&self, _caller: &str, others: &[String]) -> Vec<Answer> {
        self.asked.lock().unwrap().push(others.len());
        let (theirs, mine) = (
            self.blocked_you.lock().unwrap().clone(),
            self.you_blocked.lock().unwrap().clone(),
        );
        others
            .iter()
            .map(|p| {
                if mine.contains(p) {
                    Answer::YouBlocked
                } else if theirs.contains(p) {
                    Answer::BlockedYou
                } else {
                    Answer::Allowed
                }
            })
            .collect()
    }
}

pub struct World {
    pub guard: Arc<FakeGuard>,
    pub unit: HostUnit,
    pub host: ObjectHost,
    pub owner: PersonRef,
    pub kinds: Kinds,
    pub hosted: Vec<fs_object_host::HostedKind>,
}

/// A fresh store whose owner is the person that asks; the host serves the sheet and the three natives.
pub fn world() -> World {
    world_with(&Limits::shipped())
}

/// The same world with the limits of the module given (the data of `data/limits.toml` is the default).
pub fn world_with(limits: &Limits) -> World {
    world_guarded(limits, Some(Arc::new(FakeGuard::default())))
}

/// The same world with the guard of the pairs given (`None`: no guard attached, the words that need one refuse).
pub fn world_guarded(limits: &Limits, fake: Option<Arc<FakeGuard>>) -> World {
    built(limits, fake, false, false).expect("the host starts")
}

/// The same world, started under the policy of the sheet (its `sees` rules and `ai_access` ceilings) as the service starts the host:
/// an AI seat is heard there, and only the owner is a known reader (another person is refused at the door of `sees`).
pub fn world_policed() -> World {
    built(
        &Limits::shipped(),
        Some(Arc::new(FakeGuard::default())),
        false,
        true,
    )
    .expect("the host starts")
}

/// The world whose natives declare themselves OPEN to an AI (weaker than the `ai_access` of their kind): the host must refuse to start.
pub fn start_with_open_natives() -> Result<World, fs_object_host::StartProblem> {
    built(
        &Limits::shipped(),
        Some(Arc::new(FakeGuard::default())),
        true,
        false,
    )
}

fn built(
    limits: &Limits,
    fake: Option<Arc<FakeGuard>>,
    open_natives: bool,
    policed: bool,
) -> Result<World, fs_object_host::StartProblem> {
    let guard = fake
        .clone()
        .map_or_else(Guard::none, |g| Guard::attached(g));
    let store = Arc::new(rt().block_on(TursoStore::open_in_memory()).unwrap());
    let me_id = ObjectId::new();
    let owner = person(me_id);
    // the store has an owner: the person's own anchor object is born first (the person module's record in a real installation)
    let mut me = StoredObject::new(
        Envelope::new("Person", "me"),
        "Person",
        serde_json::json!({"title": ["me"]}),
    );
    me.envelope.id = me_id;
    rt().block_on(store.birth(&By::new("test", owner.clone()), me))
        .unwrap();
    let sheet = JsonSheet::parse("messages", COMMANDS, FORMS).unwrap();
    let hosted = sheet.kinds().expect("the sheet");
    let kinds = Kinds::of(&hosted).expect("the four kinds");
    let served = hosted.clone();
    let rights =
        HostRights::named("owner-only", &RightsCatalog::standard(), &owner).expect("a rule");
    let mut facts: Vec<CommandFacts> = hosted.iter().flat_map(|k| facts_of(k).unwrap()).collect();
    // the words the module answers itself: the facts the crate exports (object and AI bar from the sheet)
    // the ceilings are the sheet's own (ai_access of each kind): the path from the sheet to the fact runs in every test world
    let ceilings = sheet.ai_ceilings(&hosted).expect("the ceilings");
    // a host started closed bars every AI word, so its natives are declared barred too; the policed host opens what the sheet opens
    let mut own =
        fs_messages_natives::facts(&hosted, policed.then_some(&ceilings)).expect("the facts");
    if open_natives {
        for fact in &mut own {
            fact.ai = fs_kernel_interfaces::module::AiAccess::Open;
        }
    }
    facts.extend(own);
    let declared = Declaration::of(facts).expect("a declaration");
    let natives = Natives::of(handlers(&kinds, limits, &guard), sheet.declared_params())
        .with_projections(sheet.projections(&hosted).expect("the projections"))
        .with_pages(vec![
            Box::new(ConversationList),
            Box::new(Thread),
            Box::new(Search),
        ]);
    let host = if policed {
        let limits = sheet.part_limits();
        let policy = sheet
            .policy(
                &hosted,
                &PartKinds::of(&hosted, &limits),
                &owner.id.canonical(),
                Arc::new(NoGroups),
            )
            .expect("the policy of the sheet");
        ObjectHost::start_policed(
            "messages",
            store,
            owner.clone(),
            rights,
            declared,
            hosted,
            &shipped_words(),
            natives,
            &limits,
            policy,
        )?
    } else {
        ObjectHost::start_with(
            "messages",
            store,
            owner.clone(),
            rights,
            declared,
            hosted,
            &shipped_words(),
            natives,
        )?
    };
    let unit = Parts::unit(&host, &context(&owner, Actor::Person));
    Ok(World {
        guard: fake.unwrap_or_default(),
        unit,
        host,
        owner,
        kinds,
        hosted: served,
    })
}

/// The `ai_access` ceilings the sheet of the module says for `hosted`.
pub fn sheet_ceilings(hosted: &[fs_object_host::HostedKind]) -> fs_object_host::AiCeilings {
    JsonSheet::parse("messages", COMMANDS, FORMS)
        .expect("the sheet")
        .ai_ceilings(hosted)
        .expect("the ceilings")
}

pub fn context(who: &PersonRef, actor: Actor) -> Context {
    let caller = Caller::Connection(fs_kernel_way::Caller::made_up("1000", None));
    Context::from_connection(caller, actor, who.clone())
}

pub fn stamped(
    who: &PersonRef,
    key: &str,
    object: &str,
    args: &[(&str, &str)],
    actor: Actor,
) -> Stamped {
    let mut c = Command::new(
        KindName::parse(object).unwrap(),
        "Create",
        &CommandKey::parse(key).unwrap(),
    );
    for (path, text) in args {
        c = c.arg(path, text);
    }
    c.stamped_by_connection(
        context(who, actor),
        Utc::from_millis(
            1_700_000_000_000 + TICK.fetch_add(1000, std::sync::atomic::Ordering::SeqCst),
        ),
    )
}

/// A command stamped as an AI seat of `who` sent it (the door's stamp `Ai`; the person is the one who started the seat).
pub fn stamped_ai(who: &PersonRef, key: &str, object: &str, args: &[(&str, &str)]) -> Stamped {
    let mut c = Command::new(
        KindName::parse(object).unwrap(),
        "Create",
        &CommandKey::parse(key).unwrap(),
    );
    for (path, text) in args {
        c = c.arg(path, text);
    }
    c.stamped_by_connection(
        context(who, Actor::Bot).started_by(fs_kernel_interfaces::module::Initiator::Ai),
        Utc::from_millis(
            1_700_000_000_000 + TICK.fetch_add(1000, std::sync::atomic::Ordering::SeqCst),
        ),
    )
}

impl World {
    /// A word asked by the owner as a person.
    pub fn run(&self, key: &str, object: &str, args: &[(&str, &str)]) -> Result<Applied, Refusal> {
        self.run_as(&self.owner, Actor::Person, key, object, args)
    }

    /// The word as an AI seat started by the owner asks it.
    pub fn run_ai(
        &self,
        key: &str,
        object: &str,
        args: &[(&str, &str)],
    ) -> Result<Applied, Refusal> {
        let handler = Parts::handlers(&self.host).get(key).expect("a handler");
        rt().block_on(handler.run(&self.unit, &stamped_ai(&self.owner, key, object, args)))
    }

    pub fn run_as(
        &self,
        who: &PersonRef,
        actor: Actor,
        key: &str,
        object: &str,
        args: &[(&str, &str)],
    ) -> Result<Applied, Refusal> {
        let handler = Parts::handlers(&self.host).get(key).expect("a handler");
        rt().block_on(handler.run(&self.unit, &stamped(who, key, object, args, actor)))
    }

    /// The resolved kind served under the kind key `key` (`conversations`, `messages`, ...).
    pub fn kind(&self, key: &str) -> fs_record_words::ResolvedKind {
        (*self
            .hosted
            .iter()
            .find(|h| h.key == key)
            .expect("a kind")
            .kind)
            .clone()
    }

    /// The record `id` of a kind of the module, as the host reads it.
    pub fn get(&self, kind: &fs_record_words::ResolvedKind, id: &str) -> Option<Stored> {
        rt().block_on(self.unit.scoped(kind).get(id)).unwrap()
    }
}
