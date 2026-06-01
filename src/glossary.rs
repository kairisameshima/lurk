use regex::Regex;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GlossaryCategory {
    Character,
    Place,
    Species,
    Organization,
    Concept,
}

impl GlossaryCategory {
    pub fn label(&self) -> &'static str {
        match self {
            GlossaryCategory::Character => "Character",
            GlossaryCategory::Place => "Place",
            GlossaryCategory::Species => "Species",
            GlossaryCategory::Organization => "Organization",
            GlossaryCategory::Concept => "Concept",
        }
    }
}

pub struct GlossaryEntry {
    pub name: &'static str,
    pub definition: &'static str,
    pub category: GlossaryCategory,
}

/// A match found in a line of text
#[derive(Debug, Clone)]
pub struct GlossaryMatch {
    pub name: &'static str,
    pub definition: &'static str,
    pub category: GlossaryCategory,
    pub start: usize,
    pub end: usize,
}

/// Pre-compiled glossary for efficient matching
pub struct Glossary {
    entries: Vec<(&'static str, &'static str, GlossaryCategory, Regex)>,
}

impl Glossary {
    pub fn new() -> Self {
        let mut entries: Vec<_> = ENTRIES
            .iter()
            .map(|e| {
                let pattern = format!(r"(?i)\b{}\b", regex::escape(e.name));
                let re = Regex::new(&pattern).unwrap();
                (e.name, e.definition, e.category, re)
            })
            .collect();
        // Sort by name length descending so longer matches take priority
        entries.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
        Self { entries }
    }

    /// Find all glossary matches in a text string, returning non-overlapping matches
    pub fn find_matches(&self, text: &str) -> Vec<GlossaryMatch> {
        let mut matches = Vec::new();

        for (name, definition, category, re) in &self.entries {
            for m in re.find_iter(text) {
                // Check no overlap with existing matches
                let start = m.start();
                let end = m.end();
                let overlaps = matches.iter().any(|existing: &GlossaryMatch| {
                    start < existing.end && end > existing.start
                });
                if !overlaps {
                    matches.push(GlossaryMatch {
                        name,
                        definition,
                        category: *category,
                        start,
                        end,
                    });
                }
            }
        }

        matches.sort_by_key(|m| m.start);
        matches
    }

    /// Get unique terms from a set of matches (deduped by name)
    pub fn unique_terms(matches: &[GlossaryMatch]) -> Vec<(&'static str, &'static str, GlossaryCategory)> {
        let mut seen = std::collections::HashSet::new();
        let mut result = Vec::new();
        for m in matches {
            if seen.insert(m.name) {
                result.push((m.name, m.definition, m.category));
            }
        }
        result
    }
}

pub const ENTRIES: &[GlossaryEntry] = &[
    // ── Characters ──────────────────────────────────────────
    GlossaryEntry { name: "Rincewind", definition: "Wizzard (yes, with two z's) of Unseen University — the Disc's most reluctant hero", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Death", definition: "An anthropomorphic personification who SPEAKS IN CAPITALS and collects souls", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Granny Weatherwax", definition: "The most formidable witch on the Disc, practitioner of headology over magic", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Nanny Ogg", definition: "Cheerful Lancre witch, mother of many, owner of the evil cat Greebo", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Sam Vimes", definition: "Commander of the Ankh-Morpork City Watch, cynical but deeply principled", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Vimes", definition: "Commander of the Ankh-Morpork City Watch, cynical but deeply principled", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Vetinari", definition: "The Patrician of Ankh-Morpork — a brilliantly manipulative tyrant who keeps the city functional", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Carrot Ironfoundersson", definition: "A 6-foot dwarf (adopted) in the City Watch, possibly the rightful king of Ankh-Morpork", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Carrot", definition: "A 6-foot dwarf (adopted) in the City Watch, possibly the rightful king of Ankh-Morpork", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Angua", definition: "Sergeant of the City Watch, werewolf from Überwald, Carrot's partner", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Tiffany Aching", definition: "Young witch from the Chalk, trained by Granny Weatherwax, protected by the Nac Mac Feegle", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Moist von Lipwig", definition: "Reformed con artist made Postmaster General and later head of the Royal Mint by Vetinari", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Susan Sto Helit", definition: "Death's granddaughter, a sensible governess who occasionally fills in for her grandfather", category: GlossaryCategory::Character },
    GlossaryEntry { name: "the Librarian", definition: "An orangutan (formerly human wizard) who runs UU's library — do NOT call him a monkey", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Librarian", definition: "An orangutan (formerly human wizard) who runs UU's library — do NOT call him a monkey", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Cohen the Barbarian", definition: "The Disc's oldest and greatest hero, an 87-year-old barbarian with no teeth and no fear", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Nobby Nobbs", definition: "Corporal in the City Watch who carries a certificate confirming he is human", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Fred Colon", definition: "Sergeant of the City Watch, Nobby's friend, a man who avoids work with military precision", category: GlossaryCategory::Character },
    GlossaryEntry { name: "CMOT Dibbler", definition: "Cut-Me-Own-Throat Dibbler — Ankh-Morpork's most persistent street vendor of dubious sausages", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Dibbler", definition: "Cut-Me-Own-Throat Dibbler — Ankh-Morpork's most persistent street vendor of dubious sausages", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Ridcully", definition: "Archchancellor of Unseen University, a hearty outdoorsman who runs the wizards with blunt force", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Ponder Stibbons", definition: "UU's Head of Inadvisably Applied Magic, the only wizard who understands the university's computer", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Lu-Tze", definition: "A History Monk who appears as a humble sweeper but is one of the most powerful beings alive", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Magrat Garlick", definition: "Former witch of the Lancre coven, now Queen of Lancre, fond of New Age mysticism", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Agnes Nitt", definition: "Lancre witch with a split personality (Perdita) and an incredible singing voice", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Greebo", definition: "Nanny Ogg's cat — a one-eyed, battle-scarred tom feared by wolves and bears alike", category: GlossaryCategory::Character },
    GlossaryEntry { name: "the Luggage", definition: "A sentient, homicidal traveling chest made of sapient pearwood that follows Rincewind everywhere", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Luggage", definition: "A sentient, homicidal traveling chest made of sapient pearwood that follows Rincewind everywhere", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Albert", definition: "Death's manservant, actually the legendary wizard Alberto Malich who founded Unseen University", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Detritus", definition: "A troll sergeant in the City Watch, whose silicon brain works better in cold temperatures", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Cheery Littlebottom", definition: "Dwarf forensics officer in the Watch, notable for openly identifying as female", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Reg Shoe", definition: "A zombie constable in the Watch and undead rights activist", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Mr Pump", definition: "A golem assigned to shadow Moist von Lipwig and ensure he doesn't flee his duties", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Adora Belle Dearheart", definition: "Chain-smoking golem rights activist and Moist von Lipwig's love interest", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Rob Anybody", definition: "Big Man (chief) of the Nac Mac Feegle clan that protects Tiffany Aching", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Hogfather", definition: "The Discworld's jolly fat gift-bringer at Hogswatch (equivalent of Santa Claus)", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Binky", definition: "Death's pale horse — a real, living horse, not a skeletal one", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Twoflower", definition: "The Disc's first tourist, an innocent from the Agatean Empire who hires Rincewind as guide", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Weatherwax", definition: "Esme Weatherwax — the most formidable witch on the Disc", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Dorfl", definition: "A freed golem who became a watchman — one of the few beings brave enough to question the gods", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Sybil Ramkin", definition: "Lady Sybil Vimes, Sam's wife — a wealthy, kind aristocrat who breeds swamp dragons", category: GlossaryCategory::Character },
    GlossaryEntry { name: "William de Worde", definition: "Founder of the Ankh-Morpork Times, the Disc's first newspaper", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Otto Chriek", definition: "A vampire iconographer for the Times who crumbles to dust with each camera flash", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Eskarina Smith", definition: "The first female wizard on the Disc, accidentally given a wizard's staff at birth", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Mr Teatime", definition: "A deeply unsettling young Assassin (pronounced Teh-ah-tim-eh) hired to inhume the Hogfather", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Death of Rats", definition: "A small skeletal rat in a black robe who serves as Death for the rodent population", category: GlossaryCategory::Character },
    GlossaryEntry { name: "Wee Mad Arthur", definition: "A Nac Mac Feegle raised by gnomes who works as a pest controller and later joins the Watch", category: GlossaryCategory::Character },

    // ── Places ──────────────────────────────────────────────
    GlossaryEntry { name: "Ankh-Morpork", definition: "The Disc's largest city, built on the river Ankh — cosmopolitan, corrupt, and oddly functional", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Unseen University", definition: "Ankh-Morpork's school for wizards, known more for its dining hall than its academics", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Lancre", definition: "A tiny mountain kingdom ruled by King Verence, home to the Lancre witches", category: GlossaryCategory::Place },
    GlossaryEntry { name: "the Disc", definition: "The flat, circular world carried on four elephants standing on a giant turtle", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Discworld", definition: "A flat world resting on four elephants on the back of Great A'Tuin, a cosmic turtle", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Great A'Tuin", definition: "The giant star turtle who carries the four elephants who carry the Disc through space", category: GlossaryCategory::Place },
    GlossaryEntry { name: "A'Tuin", definition: "The giant star turtle who carries the four elephants who carry the Disc through space", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Überwald", definition: "A mountainous, gothic region home to vampires, werewolves, and Igors", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Uberwald", definition: "A mountainous, gothic region home to vampires, werewolves, and Igors", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Klatch", definition: "A large continent to the south, the Disc's equivalent of the Middle East and North Africa", category: GlossaryCategory::Place },
    GlossaryEntry { name: "the Chalk", definition: "A rural downland area, home to Tiffany Aching and the Nac Mac Feegle", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Pseudopolis", definition: "A rival city to Ankh-Morpork, the Disc's equivalent of a university town", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Sto Lat", definition: "A small city near Ankh-Morpork, known for its cabbages", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Cori Celesti", definition: "The great mountain at the center of the Disc, where the gods live in Dunmanifestin", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Dunmanifestin", definition: "Home of the Disc's gods, perched atop Cori Celesti", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Fourecks", definition: "XXXX — the mysterious last continent, a parody of Australia", category: GlossaryCategory::Place },
    GlossaryEntry { name: "XXXX", definition: "The last continent, a scorching land of strange creatures — a parody of Australia", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Genua", definition: "A city resembling New Orleans, once ruled by a fairy godmother gone wrong", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Agatean Empire", definition: "A powerful, insular empire on the Counterweight Continent, inspired by imperial China/Japan", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Counterweight Continent", definition: "The continent opposite Ankh-Morpork, home to the Agatean Empire", category: GlossaryCategory::Place },
    GlossaryEntry { name: "the Shades", definition: "Ankh-Morpork's most dangerous neighborhood, where even assassins tread carefully", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Sto Plains", definition: "The fertile farmland surrounding Ankh-Morpork and its neighboring cities", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Death's Domain", definition: "A pocket dimension where Death lives, with a dark garden and house decorated in black", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Ramtops", definition: "The mountain range running along the Disc's spine, home to witches and small kingdoms", category: GlossaryCategory::Place },
    GlossaryEntry { name: "the Hub", definition: "The center of the Disc, location of Cori Celesti — cold and mystical", category: GlossaryCategory::Place },
    GlossaryEntry { name: "the Rim", definition: "The edge of the Disc, where the oceans pour off into space in a great waterfall", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Ankh", definition: "The river running through Ankh-Morpork — so polluted you can walk on it", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Djelibeybi", definition: "A small, ancient kingdom obsessed with pyramids and the afterlife — parodies ancient Egypt", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Ephebe", definition: "A city of philosophers and democracy on the Klatchian coast, modeled on ancient Greece", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Omnia", definition: "A theocratic nation devoted to the god Om — setting of Small Gods", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Bonk", definition: "Capital of Überwald, a center of dwarf politics and low-king coronations", category: GlossaryCategory::Place },
    GlossaryEntry { name: "the Mended Drum", definition: "A rough tavern in Ankh-Morpork, formerly the Broken Drum — popular haunt for adventurers", category: GlossaryCategory::Place },
    GlossaryEntry { name: "Treacle Mine Road", definition: "A famous street in Ankh-Morpork with historical significance to the People's Revolution", category: GlossaryCategory::Place },

    // ── Species / Races ─────────────────────────────────────
    GlossaryEntry { name: "Nac Mac Feegle", definition: "Six-inch-tall blue-skinned pictsies — fierce, fearless warriors who drink, fight, and steal", category: GlossaryCategory::Species },
    GlossaryEntry { name: "Feegle", definition: "Six-inch-tall blue-skinned pictsies — fierce, fearless warriors who drink, fight, and steal", category: GlossaryCategory::Species },
    GlossaryEntry { name: "Igors", definition: "A clan of brilliant surgeons with a tradition of self-modification and organ recycling", category: GlossaryCategory::Species },
    GlossaryEntry { name: "Igor", definition: "A member of the Igor clan — loyal servants skilled in surgery and spare-part recycling", category: GlossaryCategory::Species },
    GlossaryEntry { name: "golem", definition: "Clay beings animated by words in their heads, once slaves, now gaining rights as free citizens", category: GlossaryCategory::Species },
    GlossaryEntry { name: "golems", definition: "Clay beings animated by words in their heads, once slaves, now gaining rights as free citizens", category: GlossaryCategory::Species },
    GlossaryEntry { name: "troll", definition: "Silicon-based beings who think better in cold weather — their brains are literally rocks", category: GlossaryCategory::Species },
    GlossaryEntry { name: "trolls", definition: "Silicon-based beings who think better in cold weather — their brains are literally rocks", category: GlossaryCategory::Species },
    GlossaryEntry { name: "dwarf", definition: "Short, bearded miners with strict cultural traditions — all dwarfs are treated as male by default", category: GlossaryCategory::Species },
    GlossaryEntry { name: "dwarfs", definition: "Short, bearded miners with strict cultural traditions — gender expression is a major social issue", category: GlossaryCategory::Species },
    GlossaryEntry { name: "vampire", definition: "Undead aristocrats from Überwald — some have sworn off blood via the Temperance League", category: GlossaryCategory::Species },
    GlossaryEntry { name: "vampires", definition: "Undead aristocrats from Überwald — some have reformed via the Black Ribbon Temperance movement", category: GlossaryCategory::Species },
    GlossaryEntry { name: "werewolf", definition: "Shapeshifters from Überwald who can switch between human and wolf forms", category: GlossaryCategory::Species },
    GlossaryEntry { name: "werewolves", definition: "Shapeshifters from Überwald who can switch between human and wolf forms", category: GlossaryCategory::Species },
    GlossaryEntry { name: "Auditors", definition: "Grey, robed entities who enforce the rules of the universe and despise individuality and life", category: GlossaryCategory::Species },
    GlossaryEntry { name: "gnome", definition: "Very small humanoids, even shorter than dwarfs, often overlooked (literally)", category: GlossaryCategory::Species },
    GlossaryEntry { name: "pictsie", definition: "Another name for the Nac Mac Feegle — tiny blue warriors from another world", category: GlossaryCategory::Species },
    GlossaryEntry { name: "banshee", definition: "An undead being whose scream can kill — one serves in the Ankh-Morpork City Watch", category: GlossaryCategory::Species },
    GlossaryEntry { name: "bogeymen", definition: "Monsters that live under beds and in dark places, terrified of being seen", category: GlossaryCategory::Species },
    GlossaryEntry { name: "Elves", definition: "Beautiful, cruel, parasitic beings from a parallel dimension — glamorous but fundamentally evil", category: GlossaryCategory::Species },
    GlossaryEntry { name: "gargoyles", definition: "Stone creatures that perch on buildings and filter rainwater through their mouths", category: GlossaryCategory::Species },
    GlossaryEntry { name: "swamp dragons", definition: "Small, unstable dragons that digest anything and frequently explode — bred as pets by Lady Sybil", category: GlossaryCategory::Species },
    GlossaryEntry { name: "Yeti", definition: "Large, intelligent creatures that can save their lives and reload from a previous point when killed", category: GlossaryCategory::Species },

    // ── Organizations ───────────────────────────────────────
    GlossaryEntry { name: "Assassins' Guild", definition: "Ankh-Morpork's most prestigious school and licensed killing organization", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Thieves' Guild", definition: "Licensed thieves who operate on a quota system — unlicensed theft is the real crime", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "City Watch", definition: "Ankh-Morpork's police force, rebuilt by Commander Vimes from a ragtag band of misfits", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "the Watch", definition: "Ankh-Morpork's police force under Commander Vimes", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Seamstresses' Guild", definition: "A guild whose members are definitely not seamstresses — Ankh-Morpork's oldest profession", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Fools' Guild", definition: "A guild of clowns and jesters where training is brutal and humor is mandatory", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Patrician", definition: "The supreme ruler of Ankh-Morpork — currently Lord Vetinari, a benevolent tyrant", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Post Office", definition: "Ankh-Morpork's mail service, revived by Moist von Lipwig from decades of neglect", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Royal Mint", definition: "Ankh-Morpork's money-making institution, reformed by Moist von Lipwig", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Beggars' Guild", definition: "Licensed beggars who operate on territories and quotas, like all Ankh-Morpork guilds", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Musicians' Guild", definition: "A guild that controls musical performances in Ankh-Morpork with an iron fist", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "History Monks", definition: "An order of monks who maintain and repair the flow of time itself", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Temperance League", definition: "A group of reformed vampires who have sworn off human blood — the Black Ribboners", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Black Ribboners", definition: "Reformed vampires who wear a black ribbon to show they've sworn off human blood", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Ankh-Morpork Times", definition: "The Disc's first newspaper, run by William de Worde", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Guild of Engravers", definition: "A guild that controlled printing before movable type disrupted their monopoly", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Silver Horde", definition: "Cohen the Barbarian's band of elderly heroes who refuse to retire from adventuring", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Golem Trust", definition: "An organization founded by Adora Belle Dearheart to buy and free golems from servitude", category: GlossaryCategory::Organization },
    GlossaryEntry { name: "Alchemists' Guild", definition: "A guild of proto-scientists whose headquarters has been rebuilt multiple times due to explosions", category: GlossaryCategory::Organization },

    // ── Concepts ────────────────────────────────────────────
    GlossaryEntry { name: "L-space", definition: "Library-space — all libraries are connected through a dimension created by knowledge", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "octarine", definition: "The eighth color, the color of magic — visible only to wizards and cats", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "narrativium", definition: "The element that powers stories — on the Disc, narrative causality is a real force", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "the Clacks", definition: "A semaphore telegraph network spanning the continent — the Disc's internet", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Clacks", definition: "A semaphore telegraph network spanning the continent — the Disc's internet", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "sapient pearwood", definition: "Magical wood from the Counterweight Continent — aware, loyal, and nearly indestructible", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "iconograph", definition: "A camera-like device containing a small demon who paints pictures very quickly", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "imp", definition: "Tiny demons used to power Discworld devices — they do the actual work inside machines", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "dis-organizer", definition: "A personal digital assistant powered by a demon — usually more trouble than it's worth", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Hogswatch", definition: "The Disc's winter holiday equivalent of Christmas, celebrated with gifts and pork", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "headology", definition: "Granny Weatherwax's term for practical psychology — making people think you've done magic", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "borrowing", definition: "A witch ability to inhabit the mind of an animal, seeing through its senses", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "sourcery", definition: "The raw, dangerous magic of a sourcerer — a wizard squared, eighth son of an eighth son of an eighth son", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "sourcerer", definition: "An eighth son of an eighth son of an eighth son — a source of raw, reality-breaking magic", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Hex", definition: "Unseen University's magical thinking engine (computer), powered by ants and bees", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "the Ankh-Morpork dollar", definition: "The city's currency, backed by Moist von Lipwig's financial reforms", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Carpe Jugulum", definition: "\"Go for the throat\" — a vampire family motto that became a rallying cry", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "morphic resonance", definition: "The tendency of things on the Disc to behave according to how stories say they should", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Rite of AshkEnte", definition: "A ritual to summon Death for a conversation — wizards use it to ask him questions", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Small Gods", definition: "Weak gods who have lost their believers and exist as faint, desperate voices", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "million-to-one chance", definition: "On the Disc, million-to-one chances succeed nine times out of ten — narrative causality", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Hubward", definition: "Direction toward the center of the Disc (the Hub) — equivalent to 'north'", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Rimward", definition: "Direction toward the edge of the Disc — equivalent to 'south'", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Turnwise", definition: "Direction of the Disc's rotation — one of the Disc's cardinal directions", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Widdershins", definition: "Counter to the Disc's rotation — one of the Disc's cardinal directions", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "GNU", definition: "A Clacks code meaning 'send the message on' — used to keep the names of dead Clacks workers alive", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Gonne", definition: "The Disc's first and only firearm — a weapon so dangerous it was locked away", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Scumble", definition: "An extremely potent Lancre cider made from apples (well, mostly apples)", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Klatchian coffee", definition: "Coffee so strong it makes you knurd — the opposite of drunk, painfully sober", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "knurd", definition: "The opposite of drunk — being so sober you see reality as it truly, horribly is", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Ook", definition: "The Librarian's primary vocabulary — means everything depending on context", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Thaum", definition: "The basic unit of magical measurement — one thaum creates one white pigeon", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Crivens", definition: "The Nac Mac Feegle's favorite exclamation — battle cry, expletive, and greeting all at once", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "First Sight", definition: "A witch ability to see what is really there, not what the mind expects to see", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Second Thoughts", definition: "The thoughts you think about the way you think — Tiffany Aching has third and fourth thoughts too", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "retrophrenology", definition: "Altering personality by hitting people on the head with hammers in precise locations", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Dark Light", definition: "On the Disc, dark is faster than light — it gets places first so light has something to illuminate", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "dried frog pills", definition: "Medication given to the Bursar to keep him approximately sane — exactly what the name suggests", category: GlossaryCategory::Concept },
    GlossaryEntry { name: "Music With Rocks In", definition: "The Disc's version of rock and roll, powered by an ancient elvish music that takes over its players", category: GlossaryCategory::Concept },
];
