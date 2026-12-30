//! French text for the card set: one row per card of [`crate::set::CARDS`],
//! in the same order. Each row repeats the English name so the tests below
//! catch a row that drifted. The English `name` stays the identity key; these
//! are only what the UI shows (see [`crate::CardDef::label`]).

/// One card's French text.
#[derive(Debug)]
pub struct CardFr {
    /// The card's English name (alignment check only).
    #[cfg_attr(not(test), allow(dead_code))]
    pub en: &'static str,
    pub name: &'static str,
    /// (name, rules text) per attack, in the card's order. An attack with no
    /// English text has none here either.
    pub attacks: &'static [(&'static str, &'static str)],
    /// The Power's (name, rules text).
    pub power: Option<(&'static str, &'static str)>,
    /// A Gear card's rules text (empty for creatures and energy).
    pub text: &'static str,
}

/// A creature (or Gear-as-Basic).
const fn c(
    en: &'static str,
    name: &'static str,
    attacks: &'static [(&'static str, &'static str)],
    power: Option<(&'static str, &'static str)>,
) -> CardFr {
    CardFr {
        en,
        name,
        attacks,
        power,
        text: "",
    }
}

/// A Gear card.
const fn t(en: &'static str, name: &'static str, text: &'static str) -> CardFr {
    CardFr {
        en,
        name,
        attacks: &[],
        power: None,
        text,
    }
}

/// An energy card.
const fn e(en: &'static str, name: &'static str) -> CardFr {
    CardFr {
        en,
        name,
        attacks: &[],
        power: None,
        text: "",
    }
}

#[rustfmt::skip]
pub static FR: &[CardFr] = &[
    // ----- Ember Rush: Fire line -----
    c("Cindrel", "Braisillon", &[
        ("Pichenette ardente", "Lancez une pièce. Si c'est face, cette attaque inflige 10 dégâts de plus."),
        ("Ruée de cendres", ""),
    ], None),
    c("Flarrow", "Flambèche", &[
        ("Mirage brûlant", "Pendant le prochain tour de votre adversaire, le Hexon en défense doit obtenir face pour attaquer."),
        ("Piqué enflammé", "Ce Hexon s'inflige 10 dégâts."),
    ], None),
    c("Pyrequill", "Bûcheplume", &[
        ("Pluie d'étincelles", "Inflige 10 dégâts à chaque Hexon du Banc adverse."),
        ("Panache infernal", "Défaussez 2 cartes Énergie Braise attachées à ce Hexon."),
    ], Some(("Cœur de braise", "Une fois pendant votre tour, attacher une énergie Braise à l'un de vos Hexons Braise ne compte pas comme votre énergie attachée du tour."))),
    // ----- Ember Rush: Fighting -----
    c("Knollop", "Mottelot", &[
        ("Jet de motte", ""),
        ("Grondement", "Inflige 10 dégâts à chaque Hexon de Banc, y compris les vôtres."),
    ], None),
    c("Knollgrim", "Mottegrogne", &[
        ("Garde de granit", "Pendant le prochain tour de votre adversaire, les attaques infligent 20 dégâts de moins à ce Hexon."),
        ("Charge furieuse", "Ce Hexon est maintenant Confus."),
    ], Some(("Croûte acérée", "Chaque fois qu'une attaque ou une carte Objet de votre adversaire inflige des dégâts à ce Hexon, son Hexon Actif subit 10 dégâts."))),
    c("Tusklet", "Défensin", &[
        ("Coup de défense", "Lancez 2 pièces. Cette attaque inflige 20 dégâts pour chaque face."),
        ("Charge sauvage", "Ce Hexon s'inflige 10 dégâts."),
    ], None),
    c("Gritfang", "Gravicroc", &[
        ("Gonflé à bloc", "Pendant votre prochain tour, l'attaque de ce Hexon inflige le double de dégâts."),
        ("Mâchoire broyeuse", "Le Hexon en défense ne peut pas battre en retraite pendant le prochain tour de votre adversaire."),
    ], None),
    // ----- Tide Mind: Water line -----
    c("Puddock", "Flaquaud", &[
        ("Crachat de bulles", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Paralysé."),
        ("Nuage de vase", "Votre adversaire ne peut pas jouer de cartes Objet pendant son prochain tour."),
    ], None),
    c("Brookhorn", "Ruissecorne", &[
        ("Remous", "Votre adversaire échange le Hexon en défense contre 1 des Hexons de son Banc."),
        ("Coup de vague", ""),
    ], None),
    c("Tidemaw", "Marégueule", &[
        ("Trempette", "Défaussez 1 carte Énergie attachée au Hexon en défense."),
        ("Grande déferlante", "Cette attaque ne peut être utilisée qu'une seule fois tant que ce Hexon reste en jeu."),
    ], Some(("Pluie apaisante", "Une fois pendant votre tour, vous pouvez retirer 10 dégâts de votre Hexon Actif."))),
    c("Shellmote", "Coquillot", &[
        ("Repli", "Lancez une pièce. Si c'est face, annulez tous les dégâts infligés à ce Hexon par des attaques pendant le prochain tour de votre adversaire."),
        ("Détrempe", "La Faiblesse du Hexon en défense devient Marée."),
    ], Some(("Coque flottante", "Tant que ce Hexon est sur votre Banc, le coût de Retraite de votre Hexon Actif diminue de 1."))),
    // ----- Tide Mind: Psychic -----
    c("Wispun", "Lueurin", &[
        ("Berceuse", "Le Hexon en défense est maintenant Endormi."),
        ("Chant du silence", "Choisissez 1 attaque du Hexon en défense : il ne pourra pas l'utiliser pendant le prochain tour de votre adversaire."),
    ], None),
    c("Wispelle", "Lueurelle", &[
        ("Brume hantée", "Le Hexon en défense est maintenant Empoisonné."),
        ("Brise-esprit", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Gravement empoisonné."),
    ], None),
    c("Glimmox", "Miroitox", &[
        ("Rayon troublant", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Confus."),
        ("Regard miroir", "Choisissez 1 attaque du Hexon en défense et utilisez-la comme cette attaque."),
    ], Some(("Aiguille mentale", "Une fois pendant votre tour, si ce Hexon était en jeu au début de votre tour, vous pouvez infliger 10 dégâts à 1 des Hexons de votre adversaire."))),
    // ----- Shared -----
    c("Scampit", "Galopiot", &[
        ("Grignotage", ""),
    ], Some(("Fouinage", "Une fois pendant votre tour, si ce Hexon était en jeu au début de votre tour, vous pouvez piocher une carte."))),
    // ----- Gear -----
    t("Trail Compass", "Boussole", "Cherchez une carte Hexon de Base dans votre deck, ajoutez-la à votre main, puis mélangez votre deck."),
    t("Lucky Satchel", "Besace fétiche", "Piochez 2 cartes."),
    t("Moss Poultice", "Cataplasme", "Retirez 30 dégâts de votre Hexon Actif."),
    t("Clearwater Vial", "Fiole limpide", "Votre Hexon Actif guérit de toutes ses altérations."),
    t("Relay Baton", "Témoin de relais", "Échangez votre Hexon Actif contre 1 des Hexons de votre Banc."),
    t("Snare Hook", "Crochet-piège", "Choisissez 1 des Hexons du Banc adverse et échangez-le contre le Hexon Actif de votre adversaire."),
    t("Drain Brush", "Brosse-siphon", "Défaussez 1 carte Énergie attachée au Hexon Actif de votre adversaire."),
    t("Spike Charm", "Talisman épineux", "Attachez cette carte à votre Hexon Actif. Ses attaques infligent 10 dégâts de plus pendant ce tour."),
    t("Bark Shield", "Bouclier d'écorce", "Attachez cette carte à 1 de vos Hexons. Les attaques lui infligent 20 dégâts de moins jusqu'à la fin du prochain tour de votre adversaire."),
    t("Recall Horn", "Cor de rappel", "Ajoutez une carte Hexon de votre défausse à votre main."),
    t("Bloom Seed", "Graine d'éclosion", "Posez une carte Éveil 2 de votre main sur le Hexon de Base correspondant en jeu. Celui-ci doit être en jeu depuis le début de votre tour."),
    t("Unwind Spray", "Brume régressive", "Le Hexon Actif éveillé de votre adversaire régresse au stade précédent. Mettez la carte du dessus dans la main de votre adversaire."),
    // ----- Energy -----
    e("Grass Energy", "Énergie Bosquet"),
    e("Fire Energy", "Énergie Braise"),
    e("Water Energy", "Énergie Marée"),
    e("Lightning Energy", "Énergie Orage"),
    e("Fighting Energy", "Énergie Roc"),
    e("Psychic Energy", "Énergie Songe"),
    e("Twofold Energy", "Énergie Double"),
    // ===== 0.4.0 expansion =====
    // ----- Grass -----
    c("Sprigget", "Brindelet", &[
        ("Entaille feuillue", ""),
        ("Appel des racines", "Cherchez une carte Énergie Bosquet dans votre deck et attachez-la à ce Hexon, puis mélangez votre deck."),
    ], None),
    c("Thornbuck", "Brocépine", &[
        ("Salve d'épines", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Empoisonné."),
        ("Coup de ramure", ""),
    ], None),
    c("Elderhart", "Sylvecerf", &[
        ("Écrasement sylvestre", "Retirez 20 dégâts de ce Hexon."),
    ], Some(("Souffle verdoyant", "Une fois pendant votre tour, vous pouvez retirer 10 dégâts de chacun de vos Hexons."))),
    c("Mirebud", "Tourbouton", &[
        ("Spore des marais", "Le Hexon en défense est maintenant Empoisonné."),
        ("Jet de sève", ""),
    ], None),
    c("Bogblossom", "Tourbefleur", &[
        ("Pollen engourdissant", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Paralysé."),
        ("Nuage putride", "Le Hexon en défense est maintenant Empoisonné."),
    ], None),
    c("Bogcrown", "Tourbereine", &[
        ("Floraison asphyxiante", "Le Hexon en défense est maintenant Gravement empoisonné."),
        ("Racine buveuse", "Retirez 30 dégâts de ce Hexon."),
    ], None),
    c("Pollenpup", "Pollinou", &[
        ("Reniflement", ""),
        ("Jet de pétales", ""),
    ], None),
    c("Honeymane", "Mielcrin", &[
        ("Nectar partagé", "Retirez 20 dégâts de chacun de vos Hexons."),
        ("Coup de crinière", ""),
    ], None),
    c("Briarhog", "Roncisson", &[
        ("Roulé-boulé", ""),
        ("Barrage de ronces", ""),
    ], Some(("Peau piquante", "Chaque fois qu'une attaque ou une carte Objet de votre adversaire inflige des dégâts à ce Hexon, son Hexon Actif subit 10 dégâts."))),
    c("Fernwhisk", "Fougerette", &[
        ("Coup d'éventail", "Échangez ce Hexon contre 1 des Hexons de votre Banc."),
        ("Tir de graine", ""),
    ], None),
    // ----- Fire -----
    c("Ashpaw", "Cendrepatte", &[
        ("Griffe chaude", ""),
        ("Bond de flammes", "Défaussez 1 carte Énergie Braise attachée à ce Hexon."),
    ], None),
    c("Blazelynx", "Brasilynx", &[
        ("Griffe de braise", ""),
        ("Ruée flamboyante", "Défaussez 1 carte Énergie Braise attachée à ce Hexon."),
    ], None),
    c("Solarlynx", "Héliolynx", &[
        ("Crinière ardente", ""),
        ("Saut supernova", "Défaussez toutes les énergies attachées à ce Hexon."),
    ], None),
    c("Kilnback", "Fourdos", &[
        ("Jet de charbon", ""),
        ("Coup de four", ""),
    ], None),
    c("Furnaceback", "Fournaidos", &[
        ("Attisement", "Cherchez une carte Énergie Braise dans votre deck et attachez-la à ce Hexon, puis mélangez votre deck."),
        ("Vague de magma", "Défaussez 2 cartes Énergie Braise attachées à ce Hexon."),
    ], None),
    c("Waxwick", "Cirèche", &[
        ("Mèche vive", "Lancez une pièce. Si c'est face, cette attaque inflige 20 dégâts de plus."),
    ], None),
    c("Cinderhorn", "Braisecorne", &[
        ("Corne brûlante", ""),
        ("Charge ardente", "Ce Hexon s'inflige 20 dégâts."),
    ], None),
    // ----- Water -----
    c("Rillet", "Ruisselin", &[
        ("Éclaboussure", ""),
        ("Coup de limon", "Défaussez 1 carte Énergie attachée au Hexon en défense."),
    ], None),
    c("Streamfin", "Nageflot", &[
        ("Nageoire tranchante", ""),
        ("Ressac", "Échangez le Hexon en défense contre 1 des Hexons du Banc adverse, de votre choix."),
    ], None),
    c("Gulfwyrm", "Golfeguivre", &[
        ("Prison de givre", "Lancez une pièce. Si c'est face, le Hexon en défense ne peut pas attaquer pendant le prochain tour de votre adversaire."),
        ("Fracas des abysses", "Défaussez 1 carte Énergie attachée au Hexon en défense."),
    ], None),
    c("Kelpup", "Varéchiot", &[
        ("Morsure salée", ""),
        ("Ligotage d'algues", "Le Hexon en défense ne peut pas battre en retraite pendant le prochain tour de votre adversaire."),
    ], None),
    c("Kelpwarden", "Gardevarech", &[
        ("Don des marées", "Cherchez une carte Énergie Marée dans votre deck et attachez-la à ce Hexon, puis mélangez votre deck."),
        ("Courant broyeur", ""),
    ], None),
    c("Frosteel", "Givranguille", &[
        ("Éclat de givre", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Paralysé."),
        ("Morsure glacée", ""),
    ], None),
    // ----- Lightning -----
    c("Sparkit", "Étincelot", &[
        ("Pincée statique", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Paralysé."),
        ("Élan électrique", "Ce Hexon s'inflige 10 dégâts."),
    ], None),
    c("Arcfang", "Arcroc", &[
        ("Morsure d'arc", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Paralysé."),
        ("Étincelle en chaîne", "Inflige 10 dégâts à chaque Hexon du Banc adverse."),
    ], None),
    c("Fulgurex", "Fulgurion", &[
        ("Éclair fourchu", "Inflige 20 dégâts à 1 des Hexons de votre adversaire."),
        ("Déluge orageux", "Lancez 4 pièces. Cette attaque inflige 30 dégâts pour chaque face."),
    ], None),
    c("Buzzlet", "Bourdonnet", &[
        ("Bzzz", ""),
        ("Aile de choc", ""),
    ], None),
    c("Hivevolt", "Ruchevolt", &[
        ("Essaim survolté", "Lancez 3 pièces. Cette attaque inflige 10 dégâts de plus pour chaque face."),
        ("Champ statique", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Paralysé."),
    ], None),
    c("Ohmlet", "Ohmelette", &[
        ("Mini-arc", "Inflige 10 dégâts à 1 des Hexons de votre adversaire."),
        ("Bourdonnement", ""),
    ], None),
    c("Ohmrunner", "Ohmcoureur", &[
        ("Courant vif", "Cherchez une carte Énergie Orage dans votre deck et attachez-la à ce Hexon, puis mélangez votre deck."),
        ("Tir sur rail", "Inflige 20 dégâts à 1 des Hexons de votre adversaire."),
    ], None),
    c("Stormox", "Taurorage", &[
        ("Corne chargée", ""),
        ("Surcharge", "Ce Hexon s'inflige 20 dégâts."),
    ], None),
    c("Zippet", "Filéclair", &[
        ("Scintillement", ""),
        ("Saut statique", "Échangez ce Hexon contre 1 des Hexons de votre Banc."),
    ], None),
    c("Flashfin", "Nagéclair", &[
        ("Morsure de choc", ""),
        ("Flash fulgurant", "Lancez une pièce. Si c'est face, cette attaque inflige 20 dégâts de plus."),
    ], None),
    // ----- Fighting -----
    c("Knollossus", "Mottecolosse", &[
        ("Piétinement sismique", "Inflige 10 dégâts à chaque Hexon de Banc, y compris les vôtres."),
        ("Chute de montagne", "Cette attaque inflige 10 dégâts de plus pour chaque tranche de 10 dégâts sur ce Hexon."),
    ], None),
    c("Brawlet", "Bagarrot", &[
        ("Petit poing", ""),
        ("Coup de rancune", "Cette attaque inflige 10 dégâts de plus pour chaque tranche de 10 dégâts sur ce Hexon."),
    ], None),
    c("Ironbrawl", "Ferbagarre", &[
        ("Contre-attaque", "Cette attaque inflige 10 dégâts de plus pour chaque tranche de 10 dégâts sur ce Hexon."),
        ("Crochet du droit", ""),
    ], None),
    c("Shalepup", "Schistiot", &[
        ("Coup de gravier", "Lancez une pièce. Si c'est face, cette attaque inflige 10 dégâts de plus."),
        ("Jet de roc", ""),
    ], None),
    c("Shalehound", "Schistedogue", &[
        ("Croc de pierre", ""),
        ("Ruée escarpée", "Le Hexon en défense ne peut pas battre en retraite pendant le prochain tour de votre adversaire."),
    ], None),
    c("Cragmastiff", "Rochemâtin", &[
        ("Morsure sismique", "Pendant le prochain tour de votre adversaire, les attaques du Hexon en défense infligent 20 dégâts de moins."),
        ("Fend-la-terre", "Défaussez 1 carte Énergie Roc attachée à ce Hexon."),
    ], None),
    c("Bouldergut", "Rocpanse", &[
        ("Poids mort", ""),
        ("Chute de rocher", ""),
    ], None),
    // ----- Psychic -----
    c("Wraithelle", "Spectrelle", &[
        ("Voile cauchemar", "Le Hexon en défense est maintenant Endormi et Empoisonné."),
        ("Siphon d'âme", "Retirez 20 dégâts de ce Hexon."),
    ], None),
    c("Dozel", "Roupillot", &[
        ("Regard somnolent", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Endormi."),
        ("Coup de rêve", ""),
    ], None),
    c("Somnitar", "Songeastre", &[
        ("Onde berceuse", "Le Hexon en défense est maintenant Endormi."),
        ("Pression mentale", ""),
    ], None),
    c("Hexlet", "Sorcelet", &[
        ("Petit sort", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Confus."),
        ("Mauvais œil", "Pendant le prochain tour de votre adversaire, le Hexon en défense doit obtenir face pour attaquer."),
    ], None),
    c("Hexmage", "Sorcemage", &[
        ("Torsion mentale", "Le Hexon en défense est maintenant Confus."),
        ("Éclair de dépit", "Cette attaque inflige 10 dégâts de plus pour chaque tranche de 10 dégâts sur le Hexon en défense."),
    ], None),
    c("Hexarch", "Sorcarque", &[
        ("Grand sortilège", "Cette attaque inflige 10 dégâts de plus pour chaque tranche de 10 dégâts sur le Hexon en défense."),
    ], Some(("Égarement", "Une fois pendant votre tour, si ce Hexon était en jeu au début de votre tour, vous pouvez lancer une pièce. Si c'est face, le Hexon Actif de votre adversaire est maintenant Confus."))),
    c("Gloamowl", "Crépuhibou", &[
        ("Regard du soir", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Endormi."),
        ("Piqué d'ombre", ""),
    ], None),
    // ----- Colorless -----
    c("Burrowbit", "Terrinot", &[
        ("Fouille", "Piochez une carte."),
        ("Bousculade", ""),
    ], None),
    c("Warrenbuck", "Garenbouquin", &[
        ("Coup de patte", ""),
        ("Fuite au terrier", "Échangez ce Hexon contre 1 des Hexons de votre Banc."),
    ], None),
    c("Warrenking", "Garenroi", &[
        ("Cavalcade", ""),
        ("Séisme de garenne", ""),
    ], Some(("Bienvenue au terrier", "Quand vous jouez ce Hexon de votre main pour éveiller un Hexon, piochez 2 cartes. Cet effet ne se déclenche pas si c'est une carte Objet qui le met en jeu."))),
    c("Pecklet", "Picorin", &[
        ("Coup de bec", ""),
        ("Battement d'ailes", "Votre adversaire échange le Hexon en défense contre 1 des Hexons de son Banc."),
    ], None),
    c("Galeheron", "Rafaléron", &[
        ("Aile tranchante", "Lancez une pièce. Si c'est face, cette attaque inflige 20 dégâts de plus."),
        ("Tourbillon", "Échangez le Hexon en défense contre 1 des Hexons du Banc adverse, de votre choix."),
    ], None),
    c("Echopup", "Échouaf", &[
        ("Jappement", ""),
        ("Écho", "Choisissez 1 attaque du Hexon en défense et utilisez-la comme cette attaque."),
    ], None),
    c("Haulox", "Halebœuf", &[
        ("Coup d'épaule", "Pendant le prochain tour de votre adversaire, les attaques infligent 20 dégâts de moins à ce Hexon."),
        ("Piétinement lourd", ""),
    ], None),
    c("Pocketmouse", "Souripoche", &[
        ("Grignote-miette", ""),
    ], Some(("Détalage", "Tant que ce Hexon est sur votre Banc, le coût de Retraite de votre Hexon Actif diminue de 1."))),
    c("Mendlark", "Pansalouette", &[
        ("Gazouillis soignant", "Retirez 20 dégâts de ce Hexon."),
        ("Air apaisant", "Retirez toutes les altérations des deux Hexons Actifs."),
    ], None),
    // ----- Gear -----
    t("Dowsing Rod", "Baguette sourcière", "Cherchez une carte Énergie de base dans votre deck, ajoutez-la à votre main, puis mélangez votre deck."),
    t("Field Guide", "Guide nature", "Cherchez une carte Hexon dans votre deck, ajoutez-la à votre main, puis mélangez votre deck."),
    t("Ash Sifter", "Tamis à cendres", "Ajoutez une carte Énergie de base de votre défausse à votre main."),
    t("Scrap Ledger", "Carnet de récup", "Ajoutez une carte Objet de votre défausse à votre main."),
    t("Clean Slate", "Table rase", "Défaussez votre main, puis piochez 7 cartes."),
    t("Grove Balm", "Baume du bosquet", "Retirez 20 dégâts de chacun de vos Hexons."),
    t("Charge Coil", "Bobine de charge", "Cherchez une carte Énergie de base dans votre deck et attachez-la à votre Hexon Actif, puis mélangez votre deck."),
    t("Jolt Wire", "Fil de choc", "Infligez 20 dégâts à 1 des Hexons de votre adversaire."),
    t("Static Net", "Filet statique", "Le Hexon Actif de votre adversaire ne peut pas battre en retraite pendant son prochain tour."),
    t("Smoke Pellet", "Fumigène", "Pendant le prochain tour de votre adversaire, son Hexon Actif doit obtenir face pour attaquer."),
    t("Venom Dart", "Dard venimeux", "Lancez une pièce. Si c'est face, le Hexon Actif de votre adversaire est maintenant Empoisonné."),
    t("Wide Satchel", "Grande besace", "Piochez 3 cartes."),
    t("Hearty Broth", "Bouillon tonique", "Retirez 50 dégâts de votre Hexon Actif."),
    // ----- Promos -----
    c("Thistlewick", "Chardomèche", &[
        ("Piqûre", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Empoisonné."),
        ("Fouet de ronces", ""),
    ], None),
    c("Brinemoth", "Saumite", &[
        ("Contre-courant", "Échangez le Hexon en défense contre 1 des Hexons du Banc adverse, de votre choix."),
        ("Gerbe saline", ""),
    ], None),
    c("Kilnfox", "Fournard", &[
        ("Attisement", "Cherchez une carte Énergie Braise dans votre deck et attachez-la à ce Hexon, puis mélangez votre deck."),
        ("Flambée", "Défaussez 1 carte Énergie Braise attachée à ce Hexon."),
    ], None),
    c("Squallkite", "Milanorage", &[
        ("Rafale statique", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Paralysé."),
        ("Piqué tonnerre", "Ce Hexon s'inflige 10 dégâts."),
    ], None),
    c("Slatebrow", "Ardoisfront", &[
        ("Rempart rocheux", "Pendant le prochain tour de votre adversaire, les attaques infligent 20 dégâts de moins à ce Hexon."),
        ("Éboulement", ""),
    ], None),
    c("Moonmoth", "Phalune", &[
        ("Ailes feutrées", "Le Hexon en défense est maintenant Endormi."),
        ("Rayon de lune", "Lancez 2 pièces. Cette attaque inflige 20 dégâts de plus pour chaque face."),
    ], None),
    c("Hexcrest", "Sorcrête", &[
        ("Garde des Six", "Pendant le prochain tour de votre adversaire, les attaques infligent 20 dégâts de moins à ce Hexon."),
        ("Frappe couronnée", ""),
    ], Some(("Calme du champion", "Ce Hexon est immunisé contre les altérations."))),
    // ----- 1.15: the base set's quick wins -----
    c("Ohmarch", "Ohmarque", &[
        ("Salve sur rail", "Inflige 10 dégâts à 1 des Hexons de votre adversaire."),
        ("Surtension", "Défaussez 1 carte Énergie Orage attachée à ce Hexon."),
    ], None),
    c("Vortegret", "Vortaigrette", &[
        ("Sillage", "Échangez ce Hexon contre 1 de vos Hexons de Banc."),
        ("Claque cyclone", "Échangez le Hexon en défense contre 1 des Hexons du Banc adverse, de votre choix."),
    ], None),
    c("Candlecrest", "Chandelhuppe", &[
        ("Bec de cire", ""),
        ("Flambée de suif", "Défaussez 1 carte Énergie Braise attachée à ce Hexon."),
    ], None),
    c("Rimemoray", "Givrurène", &[
        ("Anneau de givre", "Le Hexon en défense ne peut pas battre en retraite pendant le prochain tour de votre adversaire."),
        ("Mâchoire glaciaire", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Paralysé."),
    ], None),
    c("Gloamwarden", "Veillehibou", &[
        ("Regard de lanterne", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Endormi."),
        ("Ronde de nuit", ""),
    ], None),
    t("Padded Gloves", "Gants rembourrés", "Pendant le prochain tour de votre adversaire, les attaques de son Hexon Actif infligent 20 dégâts de moins."),
    t("Nursing Basket", "Panier de convalescence", "Posez une carte Hexon de Base de votre défausse sur votre Banc, avec des dégâts égaux à la moitié de ses PV, arrondie à la dizaine inférieure."),
    t("Chalk Almanac", "Almanach à la craie", "Regardez les 4 cartes du dessus de votre deck et reposez-les dans l'ordre de votre choix."),
    c("Blankin", "Lissou", &[
        ("À la queue leu leu", "Inflige 10 dégâts de plus pour chacun de vos Hexons de Banc."),
    ], None),
    c("Bundlet", "Baluchet", &[
        ("Petit coup d'épaule", ""),
        ("Volée de sangle", ""),
    ], None),
    c("Packram", "Portebât", &[
        ("Tête baissée", ""),
        ("Pas de caravane", "Inflige 10 dégâts de plus pour chacun de vos Hexons Neutres de Banc."),
    ], None),
    c("Caravox", "Caravaste", &[
        ("Cloche de route", ""),
        ("Longue caravane", "Inflige 10 dégâts de plus pour chacun de vos Hexons de Banc."),
    ], Some(("Large joug", "Tant que ce Hexon est sur votre Banc, le coût de Retraite de votre Hexon Actif diminue de 1."))),
    c("Hailpup", "Hélechiot", &[
        ("Appel de la route", "Cherchez une carte Hexon de Base dans votre deck et placez-la sur votre Banc, puis mélangez votre deck."),
        ("Mordillon", ""),
    ], None),
    c("Hornhound", "Cornemâtin", &[
        ("Rassemblement", "Cherchez une carte Hexon de Base dans votre deck et placez-la sur votre Banc, puis mélangez votre deck."),
        ("Charge ralliée", ""),
    ], None),
    c("Postkid", "Poteauquet", &[
        ("Montre et file", "Échangez ce Hexon contre 1 de vos Hexons de Banc."),
    ], None),
    c("Waymarker", "Baliseur", &[
        ("Bras balancé", ""),
    ], Some(("Panneaux tournés", "Une fois pendant votre tour, vous pouvez déplacer 1 énergie d'un de vos Hexons vers un autre de vos Hexons."))),
    c("Quiltlet", "Plaidou", &[
        ("Bien bordé", "Pendant le prochain tour de votre adversaire, ce Hexon subit 20 dégâts de moins des attaques."),
    ], None),
    c("Quiltusk", "Plaidogue", &[
        ("Pli pesant", "Pendant le prochain tour de votre adversaire, ce Hexon subit 20 dégâts de moins des attaques."),
        ("Plaquage molletonné", ""),
    ], None),
    c("Kettlet", "Bouillotin", &[
        ("Gorgée chaude", "Retirez 20 dégâts de ce Hexon."),
        ("Coup de bec verseur", ""),
    ], None),
    c("Kettlebuck", "Bouillouc", &[
        ("Tournée de tisane", "Retirez 10 dégâts de chacun de vos Hexons."),
        ("Débordement", "Ce Hexon s'inflige 10 dégâts."),
    ], None),
    c("Spoolit", "Bobinet", &[
        ("Bout qui dépasse", ""),
        ("Embrouille", "Le Hexon en défense ne peut pas battre en retraite pendant le prochain tour de votre adversaire."),
    ], None),
    c("Tetherfox", "Cordenard", &[
        ("Coup sec", "Échangez le Hexon en défense contre 1 des Hexons du Banc adverse, de votre choix."),
        ("Fouet de corde", ""),
    ], None),
    c("Chimelet", "Grelotin", &[
        ("Ding", ""),
    ], Some(("Carillon d'accueil", "Quand vous jouez ce Hexon de votre main sur votre Banc pendant votre tour, piochez une carte."))),
    c("Brollet", "Ombrellin", &[
        ("À l'abri", "Lancez une pièce. Si c'est face, annulez tous les dégâts infligés à ce Hexon par les attaques pendant le prochain tour de votre adversaire."),
        ("Coup de bout ferré", ""),
    ], None),
    c("Mossmuzzle", "Moussamuse", &[
        ("Lapée de feuilles", ""),
        ("Ombre partagée", "Retirez 10 dégâts de chacun de vos Hexons."),
    ], None),
    c("Emberfelt", "Feutrardent", &[
        ("Truffe tiède", ""),
        ("Bond de l'âtre", "Ce Hexon s'inflige 10 dégâts."),
    ], None),
    c("Brimfelt", "Feutrondée", &[
        ("Ébrouement", ""),
        ("Appel du ressac", "Votre adversaire échange le Hexon en défense contre 1 de ses Hexons de Banc."),
    ], None),
    c("Zapfelt", "Feutrorage", &[
        ("Frottement statique", ""),
        ("Course au logis", "Échangez ce Hexon contre 1 de vos Hexons de Banc."),
    ], None),
    c("Cairnfelt", "Feutroche", &[
        ("Patte de pierre", ""),
        ("Retranchement", "Pendant le prochain tour de votre adversaire, ce Hexon subit 20 dégâts de moins des attaques."),
    ], None),
    c("Dreamfelt", "Feutronge", &[
        ("Marque de sieste", "Le Hexon en défense est maintenant Endormi."),
        ("Regard de lune", ""),
    ], None),
    c("Seedpedlar", "Grainetrotte", &[
        ("Sème en route", "Cherchez une carte Hexon de Base dans votre deck et placez-la sur votre Banc, puis mélangez votre deck."),
        ("Sac trop lourd", "Ce Hexon s'inflige 20 dégâts."),
    ], None),
    c("Lampwalker", "Falotrek", &[
        ("Longue mèche", "Défaussez 1 carte Énergie Braise attachée à ce Hexon."),
        ("Éclat guide", "Le Hexon en défense ne peut pas battre en retraite pendant le prochain tour de votre adversaire."),
    ], None),
    c("Ferrycrane", "Passegrue", &[
        ("Passage d'eau", "Échangez ce Hexon contre 1 de vos Hexons de Banc."),
        ("Plongeon du bec", "Défaussez 1 carte Énergie Marée attachée à ce Hexon."),
    ], None),
    c("Stormcourier", "Courrifoudre", &[
        ("Secousse express", "Ce Hexon s'inflige 10 dégâts."),
        ("Colis détonant", "Cette attaque ne peut être utilisée qu'une seule fois tant que ce Hexon reste en jeu."),
    ], None),
    c("Cairnpilgrim", "Pèleroc", &[
        ("Pose une pierre", ""),
        ("Poids du pèlerin", "Ce Hexon s'inflige 10 dégâts."),
    ], None),
    c("Nightminstrel", "Songeaubade", &[
        ("Couplet berceur", "Le Hexon en défense est maintenant Endormi."),
        ("Final discordant", "Ce Hexon s'inflige 10 dégâts."),
    ], Some(("Chanson de route", "Ce Hexon ne peut être affecté par aucun état."))),
    c("Chertkit", "Silexon", &[
        ("Griffe à étincelles", ""),
        ("Coup de briquet", ""),
    ], None),
    c("Chertmane", "Silexarde", &[
        ("Frappe leste", ""),
        ("Pluie d'éclats", "Inflige 10 dégâts à chacun des Hexons de Banc de votre adversaire."),
    ], None),
    c("Tindertoad", "Crapamadou", &[
        ("Feu couvant", "Cherchez une carte Énergie Braise dans votre deck et attachez-la à ce Hexon, puis mélangez votre deck."),
        ("Langue chaude", ""),
    ], None),
    c("Bonfrog", "Grenoufeu", &[
        ("Nourrir le brasier", "Cherchez une carte Énergie Braise dans votre deck et attachez-la à ce Hexon, puis mélangez votre deck."),
        ("Ventre en feu de joie", "Défaussez 1 carte Énergie Braise attachée à ce Hexon."),
    ], None),
    c("Fordling", "Guéton", &[
        ("Passage à gué", "Cherchez une carte Hexon de Base dans votre deck et placez-la sur votre Banc, puis mélangez votre deck."),
        ("Éclaboussure du gué", ""),
    ], None),
    c("Fordstrider", "Guéarpente", &[
        ("Appel de traversée", "Échangez ce Hexon contre 1 de vos Hexons de Banc."),
        ("Vague du convoi", "Inflige 10 dégâts de plus pour chacun de vos Hexons de Banc."),
    ], None),
    c("Dripsnail", "Goutillon", &[
        ("Traînée glissante", "Le Hexon en défense ne peut pas battre en retraite pendant le prochain tour de votre adversaire."),
        ("Coup de coquille", ""),
    ], None),
    c("Spatesnail", "Cruescargot", &[
        ("Trombe", "Pendant le prochain tour de votre adversaire, ce Hexon subit 20 dégâts de moins des attaques."),
        ("Reptation de crue", ""),
    ], None),
    c("Gravelkid", "Gravichon", &[
        ("Coup de gravillons", ""),
        ("Petit coup de tête", ""),
    ], None),
    c("Scarpram", "Bélissade", &[
        ("Charge d'éboulis", "Ce Hexon s'inflige 10 dégâts."),
        ("Choc des cimes", ""),
    ], None),
    c("Milestub", "Bornillon", &[
        ("Tiens bon", "Pendant le prochain tour de votre adversaire, ce Hexon subit 20 dégâts de moins des attaques."),
        ("Coup de borne", ""),
    ], None),
    c("Milestrode", "Bornarpent", &[
        ("Tremblement de chaussée", "Inflige 10 dégâts à chaque Hexon de Banc, les vôtres comme ceux de votre adversaire."),
        ("Grande enjambée", ""),
    ], Some(("Peau de gravier", "Chaque fois qu'une attaque ou une carte Objet de votre adversaire inflige des dégâts à ce Hexon, son Hexon Actif subit 10 dégâts."))),
    c("Hedgeling", "Haiecerf", &[
        ("Picotis", ""),
        ("Ruée du fourré", ""),
    ], None),
    c("Hedgestag", "Cerfourré", &[
        ("Revers de ramure", ""),
        ("Charge de la haie", ""),
    ], Some(("Abri de verdure", "Une fois pendant votre tour, vous pouvez retirer 10 dégâts de votre Hexon Actif."))),
    c("Wirewren", "Filitelet", &[
        ("Bec sur le fil", ""),
        ("Bourdon grave", ""),
    ], None),
    c("Pylonhawk", "Pylônard", &[
        ("Fil sous tension", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Paralysé."),
        ("Haute tension", "Défaussez 1 carte Énergie Orage attachée à ce Hexon."),
    ], None),
    c("Yawnling", "Bâillonet", &[
        ("Grand bâillement", "Le Hexon en défense est maintenant Endormi."),
        ("Dodelinement", ""),
    ], None),
    c("Noddervane", "Girouronfle", &[
        ("Tour somnolent", "Le Hexon en défense est maintenant Endormi."),
        ("Rêves rassemblés", "Inflige 10 dégâts de plus pour chacun de vos Hexons de Banc."),
    ], Some(("Veille du dormeur", "Une fois pendant votre tour, vous pouvez regarder la main de votre adversaire jusqu'à la fin de votre tour."))),
    c("Meadowmane", "Préaucrin", &[
        ("Bond des trèfles", ""),
        ("Crinière des prés", "Retirez 10 dégâts de chacun de vos Hexons."),
    ], None),
    c("Bramblebore", "Ronceglier", &[
        ("Coup de groin", ""),
        ("Cavalcade des ronces", "Ce Hexon s'inflige 10 dégâts."),
    ], None),
    c("Swarmspire", "Essaimflèche", &[
        ("Dards épars", "Inflige 10 dégâts à chacun des Hexons de Banc de votre adversaire."),
        ("Frappe de la flèche", "Défaussez 2 cartes Énergie Orage attachées à ce Hexon."),
    ], None),
    c("Thunderyoke", "Jougtonnerre", &[
        ("Décharge du joug", ""),
        ("Tonnerre du troupeau", "Inflige 10 dégâts de plus pour chacun de vos Hexons de Banc."),
    ], None),
    c("Reveriarch", "Songearque", &[
        ("Paupières lourdes", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Endormi."),
        ("Marée nocturne", ""),
    ], Some(("Rêves troqués", "Une fois pendant votre tour, vous pouvez déplacer 10 dégâts d'un Hexon de votre adversaire vers un autre de ses Hexons. Cela ne peut pas le mettre K.O."))),
    c("Prismox", "Prismoche", &[
        ("Miroitement", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Confus."),
        ("Lumière fendue", "Inflige 10 dégâts à 1 des Hexons de votre adversaire."),
    ], None),
    // ----- Crossroads: Gear and special energy -----
    t("Caravan Whistle", "Sifflet de caravane", "Cherchez une carte Hexon de Base dans votre deck et placez-la sur votre Banc, puis mélangez votre deck."),
    t("Barter Blanket", "Tapis de troc", "Échangez une carte Hexon de votre main contre une carte Hexon de votre deck, puis mélangez votre deck."),
    t("Homeward Lantern", "Lanterne du retour", "Reprenez en main la carte de Base de 1 de vos Hexons de Banc et défaussez toutes ses autres cartes."),
    t("Second Wind Flask", "Gourde du second souffle", "Piochez 2 cartes, plus 1 carte par Récompense prise par votre adversaire."),
    t("Roadside Salve", "Baume des chemins", "Votre Hexon Actif guérit de toutes ses altérations. Retirez-lui 40 dégâts. Il lui faut à la fois des dégâts et une altération."),
    t("Pilgrim's Atlas", "Atlas du pèlerin", "Cherchez une carte Hexon Éveil 1 ou Éveil 2 dans votre deck, ajoutez-la à votre main, puis mélangez votre deck."),
    t("Folded Road Map", "Carte routière pliée", "Regardez les 3 cartes du dessus de votre deck, reposez-les dans l'ordre de votre choix, puis piochez une carte."),
    t("Camp Stew", "Ragoût de halte", "Retirez 10 dégâts de chacun de vos Hexons."),
    e("Waystone Energy", "Énergie Jalon"),
    e("Boomerang Energy", "Énergie Boomerang"),
    e("Campfire Energy", "Énergie Feu de camp"),
    e("Rooted Energy", "Énergie Enracinée"),
    c("Ridged Shard", "Éclat strié", &[
        ("Bord ébréché", ""),
    ], None),
    c("Glowing Shard", "Éclat luisant", &[
        ("Pâle lueur", ""),
    ], None),
    c("Lodecrawl", "Filonpatte", &[
        ("Pincée de gravier", ""),
        ("Râpe-veine", ""),
    ], None),
    c("Lodecolossus", "Filoncolosse", &[
        ("Poids enfoui", ""),
        ("Séisme des galeries", "Inflige 10 dégâts à chacun des Hexons de Banc de votre adversaire."),
    ], None),
    c("Lanternewt", "Lanterzard", &[
        ("Douce clarté", ""),
        ("Claque de collerette", ""),
    ], None),
    c("Lanternwyrm", "Lanterguivre", &[
        ("Lumière froide", ""),
        ("Anneaux de lanterne", ""),
    ], Some(("Regard du lac", "Une fois pendant votre tour, vous pouvez regarder la main de votre adversaire jusqu'à la fin de votre tour."))),
    c("Weirshell", "Barracoque", &[
        ("Claque d'écluse", ""),
        ("Digue dressée", "Pendant le prochain tour de votre adversaire, ce Hexon subit 20 dégâts de moins des attaques."),
    ], None),
    c("Bastionap", "Sommerempart", &[
        ("Lourde volte", ""),
    ], Some(("Repos du socle", "Les dégâts de 40 ou plus infligés à ce Hexon sont annulés, sauf s'ils viennent d'un Pouvoir."))),
    c("Welldrowse", "Dormepuits", &[
        ("Soupir en cercles", ""),
    ], Some(("Grand silence", "Tant que ce Hexon est en jeu, tous les autres Pouvoirs cessent de fonctionner."))),
    c("Bellslumber", "Dortecloche", &[
        ("Poussée du jusant", ""),
    ], Some(("Carapace sonnante", "Les dégâts infligés à ce Hexon sont réduits de moitié, arrondis à la dizaine inférieure, sauf s'ils viennent d'un Pouvoir."))),
    c("Kilndoze", "Somnefour", &[
        ("Braise couvée", ""),
    ], Some(("Vieil émail", "Les attaques des Hexons éveillés adverses n'infligent aucun dégât à ce Hexon. Tant qu'il est votre Hexon Actif, leurs attaques à dégâts n'ont aucun autre effet sur lui. Tant que le Hexon Actif de votre adversaire est éveillé, les cartes Objet de cet adversaire ne peuvent pas non plus infliger de dégâts à ce Hexon."))),
    c("Ringsleep", "Dorcerne", &[
        ("Racine remuée", ""),
    ], Some(("Heure en bourgeon", "Tant que ce Hexon est en jeu, aucun joueur ne peut éveiller de Hexon."))),
    c("Rodroost", "Perchorage", &[
        ("Arc somnolent", ""),
    ], Some(("Voile statique", "Quand une attaque à dégâts touche ce Hexon, ou qu'une attaque ou une carte Objet doit lui infliger des dégâts, lancez une pièce. Si c'est face, annulez ces dégâts et les autres effets de l'attaque sur lui."))),
    // ----- Deep Seals: the other Hexons, Gear and special energy -----
    c("Seamkin", "Veinot", &[
        ("Éclat", ""),
        ("Épaulée", "Lancez une pièce. Si c'est face, cette attaque inflige 20 dégâts de plus."),
    ], None),
    c("Seamburrow", "Veinterrier", &[
        ("Griffe fouisseuse", ""),
        ("Jet de gravats", "Inflige 10 dégâts à 1 des Hexons de votre adversaire."),
    ], None),
    c("Strataking", "Stratarque", &[
        ("Heurt du pilier", ""),
        ("Grand éboulement", "Inflige 10 dégâts à chacun des Hexons de Banc de votre adversaire."),
    ], None),
    c("Aditling", "Galerot", &[
        ("Calage", ""),
        ("Toc de roche", ""),
    ], None),
    c("Aditguard", "Galegarde", &[
        ("Étayage", "Pendant le prochain tour de votre adversaire, ce Hexon subit 20 dégâts de moins des attaques."),
        ("Charge du boyau", ""),
    ], Some(("Appuis fermes", "Ce Hexon ne peut pas être affecté par les altérations."))),
    c("Drillet", "Vrillon", &[
        ("Forage", ""),
        ("Giclée de gravier", "Inflige 10 dégâts à 1 des Hexons de votre adversaire."),
    ], None),
    c("Drillmaw", "Vrillegueule", &[
        ("Pierraille", "Lancez 2 pièces. Cette attaque inflige 20 dégâts de plus pour chaque face."),
        ("Tir de faille", "Inflige 20 dégâts à 1 des Hexons de votre adversaire."),
    ], None),
    c("Anvilbrawl", "Cognenclume", &[
        ("Poing marteau", ""),
        ("Chute d'enclume", "Défaussez 1 carte Énergie Roc attachée à ce Hexon."),
    ], None),
    c("Geodegut", "Ventrégéode", &[
        ("Bouchée de roche", "Retirez 30 dégâts de ce Hexon."),
        ("Roule-bedaine", "Inflige 10 dégâts à chacun des Hexons de Banc de votre adversaire."),
    ], None),
    c("Lumlet", "Lueurot", &[
        ("Clin pâle", ""),
        ("Frôlement muet", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Endormi."),
    ], None),
    c("Lumshade", "Lueurombre", &[
        ("Piqûre d'ombre", "Inflige 10 dégâts à 1 des Hexons de votre adversaire."),
        ("Onde trouble", ""),
    ], None),
    c("Lumarbiter", "Lueurarbitre", &[
        ("Rayon peseur", "Inflige 10 dégâts à 1 des Hexons de votre adversaire."),
        ("Verdict de lanterne", ""),
    ], Some(("Balance des songes", "Une fois pendant votre tour, vous pouvez déplacer 10 dégâts d'un Hexon de votre adversaire vers un autre. Cela ne peut pas le mettre K.O."))),
    c("Dustfly", "Poudraile", &[
        ("Bouffée de poudre", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Confus."),
        ("Tape d'aile", ""),
    ], None),
    c("Dustseer", "Poudrevoyant", &[
        ("Souffle blême", ""),
    ], Some(("Lecture des poudres", "Une fois pendant votre tour, vous pouvez regarder la main de votre adversaire jusqu'à la fin de votre tour."))),
    c("Murmurkin", "Chuchotin", &[
        ("Chuchotis", ""),
        ("Pincée d'écho", "Inflige 10 dégâts à 1 des Hexons de votre adversaire."),
    ], None),
    c("Murmurmaw", "Chuchogueule", &[
        ("Murmure grave", "Pendant le prochain tour de votre adversaire, le Hexon en défense doit obtenir face pour attaquer."),
        ("Songes répandus", "Inflige 10 dégâts à chacun des Hexons de Banc de votre adversaire."),
    ], None),
    c("Gloamregent", "Brunerégent", &[
        ("Serre du soir", "Inflige 10 dégâts à 1 des Hexons de votre adversaire."),
        ("Lanterne noire", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Endormi."),
    ], None),
    c("Siltfry", "Vasillon", &[
        ("Pichenette de vase", ""),
        ("Claquebulle", ""),
    ], None),
    c("Siltgill", "Vasouïe", &[
        ("Coulée de vase", ""),
        ("Barattage", "Lancez une pièce. Si c'est face, cette attaque inflige 20 dégâts de plus."),
    ], None),
    c("Siltlord", "Vasarque", &[
        ("Reflux", "Inflige 10 dégâts à 1 des Hexons de votre adversaire."),
        ("Crue engloutissante", "Inflige 10 dégâts à chacun des Hexons de Banc de votre adversaire."),
    ], Some(("Courant de chaussée", "Une fois pendant votre tour, vous pouvez échanger votre Hexon Actif avec 1 de vos Hexons de Banc."))),
    c("Clamlet", "Palourdin", &[
        ("Pince-clapet", ""),
        ("Coquille close", "Lancez une pièce. Si c'est face, annulez tous les dégâts infligés à ce Hexon par des attaques pendant le prochain tour de votre adversaire."),
    ], None),
    c("Clamvault", "Palourdecoffre", &[
        ("Coffre verrouillé", "Pendant le prochain tour de votre adversaire, ce Hexon subit 20 dégâts de moins des attaques."),
        ("Jet sous pression", ""),
    ], None),
    c("Weirlet", "Bondine", &[
        ("Éclaboussure vive", ""),
        ("Coup de queue", ""),
    ], None),
    c("Weireel", "Bondanguille", &[
        ("Filer l'eau", "Échangez ce Hexon contre 1 de vos Hexons de Banc."),
        ("Double ride", "Lancez 2 pièces. Cette attaque inflige 30 dégâts pour chaque face."),
    ], None),
    c("Coalpip", "Houillot", &[
        ("Jet de charbon", ""),
        ("Poussée chaude", "Lancez une pièce. Si c'est face, cette attaque inflige 20 dégâts de plus."),
    ], None),
    c("Coalbrute", "Houillosse", &[
        ("Toux de cendre", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Confus."),
        ("Charge de fournaise", "Ce Hexon s'inflige 20 dégâts."),
    ], None),
    c("Flueling", "Conduiton", &[
        ("Nuage de suie", "Pendant le prochain tour de votre adversaire, le Hexon en défense doit obtenir face pour attaquer."),
        ("Pichenette de suie", ""),
    ], None),
    c("Fluestack", "Conduitour", &[
        ("Attisement", "Cherchez dans votre deck une carte Énergie Braise, attachez-la à ce Hexon, puis mélangez votre deck."),
        ("Souffle de cheminée", "Inflige 10 dégâts à chacun des Hexons de Banc de votre adversaire."),
    ], None),
    c("Sporeling", "Sporelet", &[
        ("Toc de spore", ""),
        ("Bouffée moisie", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Empoisonné."),
    ], None),
    c("Sporecap", "Sporecoiffe", &[
        ("Nuée de spores", "Le Hexon en défense est maintenant Empoisonné."),
        ("Coup de chapeau", ""),
    ], None),
    c("Sporethrone", "Sporetrône", &[
        ("Poids de la voûte", "Inflige 10 dégâts à chacun des Hexons de Banc de votre adversaire."),
        ("Envahissement", "Retirez 10 dégâts de chacun de vos Hexons."),
    ], Some(("Canal des racines", "Une fois pendant votre tour, vous pouvez déplacer 1 énergie d'un de vos Hexons vers un autre de vos Hexons."))),
    c("Fernstalker", "Fougèrôdeur", &[
        ("Coup de fronde", ""),
        ("Fronde enroulée", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Paralysé."),
    ], None),
    c("Galvit", "Galvin", &[
        ("Tic électrique", ""),
        ("Bond d'étincelle", "Lancez une pièce. Si c'est face, cette attaque inflige 20 dégâts de plus."),
    ], None),
    c("Galvanox", "Galvanoir", &[
        ("Arc fourchu", "Inflige 10 dégâts à 1 des Hexons de votre adversaire."),
        ("Décharge", "Défaussez 1 carte Énergie Orage attachée à ce Hexon."),
    ], None),
    c("Coilet", "Spiron", &[
        ("Morsure en spire", ""),
        ("Étreinte statique", "Lancez une pièce. Si c'est face, le Hexon en défense est maintenant Paralysé."),
    ], None),
    c("Coilserpent", "Spiressaim", &[
        ("Fouet d'éclair", "Lancez une pièce. Si c'est face, cette attaque inflige 40 dégâts."),
        ("Spire tonnante", "Inflige 10 dégâts à chacun des Hexons de Banc de votre adversaire."),
    ], None),
    t("Muffling Moss", "Mousse étouffante", "Le Pouvoir du Hexon Actif de votre adversaire cesse de fonctionner jusqu'à la fin de son prochain tour."),
    t("Surveyor's Lens", "Loupe d'arpentage", "Regardez la main de votre adversaire jusqu'à la fin de votre tour."),
    t("Backfill Cart", "Wagonnet de remblai", "Mélangez à votre deck 1 de vos Hexons de Banc et toutes les cartes qui lui sont attachées."),
    t("Sifting Tray", "Tamis de fouille", "Regardez les 3 cartes du dessus de votre deck, replacez-les dans l'ordre de votre choix, puis piochez une carte."),
    t("Siphon Cord", "Cordon siphon", "Déplacez 1 énergie d'un de vos Hexons vers un autre de vos Hexons."),
    t("Salvage Winch", "Treuil de récupération", "Défaussez la dernière carte Énergie attachée à votre Hexon Actif. Placez dans votre main jusqu'à 2 cartes Énergie de base de votre défausse."),
    t("Pit Prop", "Étai de mine", "Pendant le prochain tour de votre adversaire, votre Hexon Actif subit 30 dégâts de moins des attaques."),
    t("Sealstone Slab", "Dalle de sceau", "Pendant le prochain tour de votre adversaire, les attaques infligeant moins de 40 dégâts à votre Hexon Actif ne lui en infligent aucun."),
    t("Ache Thread", "Fil à douleur", "Déplacez 20 dégâts d'un Hexon de votre adversaire vers un autre. Cela ne peut pas le mettre K.O."),
    t("Digger's Haversack", "Besace de fouille", "Cherchez dans votre deck une carte Énergie de base, ajoutez-la à votre main, mélangez votre deck, puis piochez une carte."),
    e("Faultline Energy", "Énergie Faille"),
    e("Stillwater Energy", "Énergie Eau Dormante"),
    e("Lodestar Energy", "Énergie Étoile Guide"),
];

#[cfg(test)]
mod tests {
    use super::FR;
    use crate::card::CardKind;
    use crate::set::CARDS;

    /// One French row per card, in order, with the same attacks, Power and
    /// Gear text, nothing left empty that English fills, and unique names.
    #[test]
    fn french_rows_match_the_set() {
        assert_eq!(FR.len(), CARDS.len(), "one French row per card");
        for (i, (c, f)) in CARDS.iter().zip(FR).enumerate() {
            assert_eq!(f.en, c.name, "row {i} is out of order");
            assert!(!f.name.trim().is_empty(), "{}: no French name", c.name);
            assert!(
                FR[..i].iter().all(|g| g.name != f.name),
                "{}: French name {} used twice",
                c.name,
                f.name
            );
            let (attacks, power, text) = match &c.kind {
                CardKind::Creature(cr) | CardKind::GearBasic(cr) => {
                    (cr.attacks, cr.power.as_ref(), "")
                }
                CardKind::Gear(t) => (&[][..], None, t.text),
                CardKind::Energy(_) => (&[][..], None, ""),
            };
            assert_eq!(f.attacks.len(), attacks.len(), "{}: attack count", c.name);
            for (a, (name, rules)) in attacks.iter().zip(f.attacks) {
                assert!(
                    !name.is_empty(),
                    "{}: {} has no French name",
                    c.name,
                    a.name
                );
                assert_eq!(
                    a.text.is_empty(),
                    rules.is_empty(),
                    "{}: {} text",
                    c.name,
                    a.name
                );
            }
            assert_eq!(power.is_some(), f.power.is_some(), "{}: Power", c.name);
            if let (Some(p), Some((name, rules))) = (power, f.power) {
                assert!(
                    !name.is_empty() && !rules.is_empty(),
                    "{}: {}",
                    c.name,
                    p.name
                );
            }
            assert_eq!(text.is_empty(), f.text.is_empty(), "{}: Gear text", c.name);
        }
    }

    /// Two different attacks never share a French name.
    #[test]
    fn a_french_attack_name_means_one_attack() {
        let mut seen = std::collections::HashMap::new();
        for (c, f) in CARDS.iter().zip(FR) {
            let attacks = c.creature().map_or(&[][..], |cr| cr.attacks);
            for (a, (fr, _)) in attacks.iter().zip(f.attacks) {
                let en = *seen.entry(*fr).or_insert(a.name);
                assert_eq!(en, a.name, "{fr} names two attacks");
            }
        }
    }

    /// The names chosen in #653: each new one is in the set, no old one is.
    #[test]
    fn the_renamed_names_are_the_chosen_ones() {
        let mut all = Vec::new();
        for f in FR {
            all.push(f.name);
            all.extend(f.attacks.iter().map(|(n, _)| *n));
            all.extend(f.power.map(|(n, _)| n));
        }
        let new = [
            "Énergie Étoile Guide",
            "Énergie Jalon",
            "Cavalcade",
            "Cavalcade des ronces",
            "Nourrir le brasier",
            "Retranchement",
            "Passage à gué",
            "Coup de ramure",
            "Revers de ramure",
            "Jet de charbon",
        ];
        for name in new {
            assert!(all.contains(&name), "{name} is missing from the set");
        }
        let old = [
            "Énergie Filante",
            "Énergie Pierre de route",
            "Débandade",
            "Débandade des ronces",
            "Nourrit le brasier",
            "Creuse et tiens",
            "Entre dans l'eau",
            "Coup de bois",
            "Revers de bois",
            "Jet de houille",
        ];
        for name in old {
            assert!(!all.contains(&name), "{name} is an old name");
        }
    }

    /// The accessors switch with the language; the identity name doesn't.
    #[test]
    fn labels_follow_the_language() {
        use crate::lang::{set_lang, Lang};
        let c = &CARDS[0];
        let a = &c.creature().unwrap().attacks[0];
        set_lang(Lang::Fr);
        let fr = (c.label(), a.label(), a.rules(), c.name);
        set_lang(Lang::En);
        assert_eq!(fr.0, FR[0].name);
        assert_eq!(fr.1, FR[0].attacks[0].0);
        assert_eq!(fr.2, FR[0].attacks[0].1);
        assert_eq!(fr.3, "Cindrel");
        assert_eq!(c.label(), "Cindrel");
        assert_eq!(a.label(), a.name);
    }
}
