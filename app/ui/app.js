const { invoke } = window.__TAURI__.core;
const $ = (id) => document.getElementById(id);

let donnees = { lecons: [], erreurs: [], langues: {}, progression: {} };
let langue = "en";
let version = null; // de SolidCraft, connue après la première connexion
let vue = { ecran: "liste" }; // liste | presentation | etape | exercice | bilan | creer | creerEtape | creerExercice
let brouillon = null; // la leçon en train d'être créée
let occupe = false;
const ouverts = {}; // dossiers que l'utilisateur a ouverts ou fermés

/** Un texte de l'appli ; en anglais s'il n'est pas encore traduit. */
const T = (cle, valeurs = {}) => Object.entries(valeurs).reduce((t, [k, v]) => t.replaceAll(`{${k}}`, v), donnees.langues[langue]?.[cle] ?? donnees.langues.en[cle]);

/** Un texte de leçon : dans la langue choisie, sinon dans une de celles que l'auteur a écrites. */
const langueDe = (t) => (t[langue] ? langue : t.en ? "en" : Object.keys(t)[0]);
const texte = (t) => t[langueDe(t)] ?? "";
/** Pour la voix : une leçon écrite en une seule langue se lit avec une voix de cette langue. */
const dit = (t) => ({ texte: texte(t), langue: langueDe(t) });

function creer(balise, options = {}, ...enfants) {
  const e = Object.assign(document.createElement(balise), options);
  e.append(...enfants);
  return e;
}

function message(texte, erreur = false) {
  $("message").textContent = texte ?? "";
  $("message").hidden = !texte;
  $("message").classList.toggle("erreur", erreur);
}

/** Durée des gestes et débit de la voix. */
const VITESSES = { lente: { lenteur: 1.7, debit: 0.85 }, normale: { lenteur: 1, debit: 1 }, rapide: { lenteur: 0.6, debit: 1.2 } };
const vitesse = () => VITESSES[donnees.progression.vitesse] ?? VITESSES.normale;
const autoActif = () => donnees.progression.auto ?? false;
const voixActive = () => donnees.progression.voix ?? true;

/** Ce que la voix lit sur l'écran affiché. */
function aLire() {
  const { ecran, lecon: l, n, fautes } = vue;
  if (ecran === "presentation") return [dit(l.titre), dit(l.resume), consigne()];
  if (ecran === "etape") return [dit(l.etapes[n].titre), dit(l.etapes[n].texte), T("ou") + " :", dit(l.etapes[n].ou)];
  if (ecran === "indice") return [T("indiceVu") + " :", dit(l.etapes[n].titre), dit(l.etapes[n].ou)];
  if (ecran === "exercice") return [T("exercice"), dit(l.exercice.enonce)];
  if (ecran === "bilan") return fautes.length ? [T("pasEncore"), ...fautes.map((f) => T(f.code, f.valeurs))] : [T("reussi"), ...(l.exercice.reussi ? [dit(l.exercice.reussi)] : [])];
  return [];
}

let lu = null; // l'écran déjà lu ; null pour le relire

/** Lit l'écran à voix haute quand il change, avec les voix de Windows (rien ne part sur internet). */
function lireEcran() {
  const cle = voixActive() ? [vue.ecran, vue.lecon?.id, vue.n, langue].join() : "muet";
  if (cle === lu) return;
  lu = cle;
  speechSynthesis.cancel();
  if (!voixActive()) return;
  dire(aLire());
}

/** Ajoute des phrases à la suite de celles que la voix lit déjà. */
function dire(textes) {
  if (!voixActive()) return;
  for (const t of textes) {
    const l = t.langue ?? langue;
    const possibles = speechSynthesis.getVoices().filter((v) => v.localService && v.lang.startsWith(l));
    const preferee = donnees.langues[l]?.voixPreferee;
    const voix = possibles.find((v) => preferee && v.name.includes(preferee)) ?? possibles[0];
    if (!voix) return message(T("sansVoix", { langue: donnees.langues[l]?.nom ?? l }));
    const phrase = (t.texte ?? t).replaceAll("×", T("par")).replaceAll("Ø", T("diam"));
    speechSynthesis.speak(Object.assign(new SpeechSynthesisUtterance(phrase), { voice: voix, lang: voix.lang, rate: vitesse().debit }));
  }
}

function regler(cle, valeur) {
  donnees.progression[cle] = valeur;
  dessiner();
  enregistrer().catch((e) => message(String(e), true));
  if (cle === "auto") enchainer();
}

const encoreUneEtape = () => vue.ecran === "etape" && !vue.incomplete && vue.n + 1 < vue.lecon.etapes.length;
const pause = (ms) => new Promise((r) => setTimeout(r, ms));

/** Passe seule à l'étape suivante, quand la voix a fini ou après le temps de lire. */
async function enchainer() {
  const depart = vue;
  const attendu = () => autoActif() && vue === depart && !occupe && encoreUneEtape();
  if (!attendu()) return;
  if (!voixActive()) await pause(aLire().map((t) => t.texte ?? t).join(" ").length * 40 * vitesse().lenteur);
  while (attendu() && (speechSynthesis.speaking || speechSynthesis.pending)) await pause(200);
  await pause(1200);
  if (attendu()) jouer(depart.n + 1);
}

/** Ce que l'appli attend de l'utilisateur sur l'écran affiché. */
function consigne() {
  const { ecran, lecon: l, n, fautes, incomplete } = vue;
  if (ecran === "liste") return T("tourListe");
  if (ecran === "presentation") return T("tourClic", { bouton: T("commencer") });
  if (ecran === "etape") return incomplete ? T("tourEchec") : T("tourClic", { bouton: T(n + 1 < l.etapes.length ? "suivant" : "aMoi") });
  if (ecran === "creer") return T("tourCreer");
  if (ecran === "creerEtape") return T("tourCreerEtape");
  if (ecran === "creerExercice") return T("tourCreerExercice");
  if (ecran === "exercice") return T("tourExercice");
  if (ecran === "indice") return T("tourIndice");
  return fautes.length ? T("tourCorriger") : T("tourClic", { bouton: T("suite") });
}

let annonce = null; // ce que l'appli est en train de faire

/** Le bandeau « à qui le tour », toujours affiché. */
function dessinerEtat() {
  const seul = autoActif() && encoreUneEtape();
  document.body.classList.toggle("travail", occupe || seul);
  $("etat").textContent = occupe ? annonce ?? T("patientez") : seul ? T("laSuite") : consigne();
}

function annoncer(texte) {
  annonce = texte;
  dessinerEtat();
}

/** Lance un travail dans SolidCraft : boutons éteints pendant ce temps, erreur affichée en bas. */
async function travailler(quoi, travail) {
  if (occupe) return;
  occupe = true;
  annonce = quoi;
  message(null);
  dessiner();
  let erreur = null;
  try {
    await travail();
  } catch (e) {
    erreur = { DEMO_FERMEE: T("demoFermee"), RIEN_DE_NEUF: T("rienDeNeuf"), SANS_CORPS: T("aucun-corps") }[e] ?? (donnees.langues.en[e] ? T(e) : String(e));
  }
  occupe = false;
  if (erreur) message(erreur, true);
  dessiner();
  if (!(autoActif() && encoreUneEtape())) dire([consigne()]); // après ce que la voix est en train de lire
}

async function connecter() {
  if (!version) annoncer(T("ouverture"));
  version = await invoke("connecter");
}

function jouer(n) {
  const l = vue.lecon;
  return travailler(T("regardez"), async () => {
    await connecter();
    vue = { ecran: "etape", lecon: l, n, incomplete: true };
    lu = null;
    annoncer(T("regardez"));
    dessiner();
    vue.manque = await invoke("jouer", { id: l.id, n, lenteur: vitesse().lenteur });
    vue.incomplete = false;
  }).then(enchainer);
}

/** Remontre l'étape d'avant ; depuis la première, revient à la présentation. */
function precedent() {
  const { lecon, n } = vue;
  if (n > 0) return jouer(n - 1);
  return travailler(null, async () => {
    await invoke("revenir", { n });
    vue = { ecran: "presentation", lecon };
  });
}

function exercice() {
  const l = vue.lecon;
  return travailler(T("ouverture"), async () => {
    await connecter();
    await invoke("exercice", { id: l.id });
    vue = { ecran: "exercice", lecon: l };
  });
}

function verifier() {
  const l = vue.lecon;
  return travailler(T("verification"), async () => {
    const fautes = await invoke("verifier", { id: l.id });
    vue = { ecran: "bilan", lecon: l, fautes };
    lu = null;
    if (!fautes.length) {
      donnees.progression.reussies = [...new Set([...(donnees.progression.reussies ?? []), l.id])];
      await enregistrer();
    }
  });
}

function indice() {
  const l = vue.lecon;
  return travailler(T("indiceCherche"), async () => {
    const n = await invoke("indice", { id: l.id, lenteur: vitesse().lenteur });
    if (n === null) return message(T("toutJuste"));
    vue = { ecran: "indice", lecon: l, n };
  });
}

function refaireDemo() {
  const l = vue.lecon;
  return travailler(null, async () => {
    await invoke("oublier_demo");
    vue = { ecran: "presentation", lecon: l };
  });
}

function versListe() {
  return travailler(null, async () => {
    await invoke("oublier_demo");
    vue = { ecran: "liste" };
  });
}

/** Un texte saisi par l'auteur, dans la langue de l'appli. */
const saisi = (t) => ({ [brouillon.langue]: t.trim() });

function creerLecon() {
  brouillon ??= { langue, titre: "", resume: "", auteur: "", dossier: "", etapes: [], etape: {}, exercice: {} };
  if (!brouillon.commence) {
    vue = { ecran: "creer" };
    return dessiner();
  }
  return travailler(T("reprise"), async () => {
    await connecter();
    await invoke("creer_reprendre", { titre: brouillon.titre.trim(), etapes: brouillon.etapes.map((e) => e.etape.commandes), vue: brouillon.etapes.at(-1)?.camera });
    vue = { ecran: "creerEtape" };
  });
}

let sauvegarde = null;
/** Garde le brouillon sur le disque, un instant après le dernier changement. */
function sauverBrouillon(delai = 400) {
  clearTimeout(sauvegarde);
  sauvegarde = setTimeout(() => invoke("garder_brouillon", { brouillon }).catch((e) => message(String(e), true)), delai);
}

/** Demande un second clic : le brouillon est effacé pour de bon. */
function abandonner() {
  if (!vue.abandon) {
    vue.abandon = true;
    return dessiner();
  }
  brouillon = null;
  sauverBrouillon(0);
  vue = { ecran: "liste" };
  dessiner();
}
const boutonAbandonner = () => bouton(T(vue.abandon ? "abandonnerSur" : "abandonner"), abandonner);

function commencerCreation() {
  if (!brouillon.titre.trim()) return message(T("ilManque", { quoi: T("champTitre") }), true);
  return travailler(T("ouverture"), async () => {
    await connecter();
    await invoke("creer_commencer", { titre: brouillon.titre.trim() });
    brouillon.commence = true;
    vue = { ecran: "creerEtape" };
  });
}

function garderEtape() {
  const { titre, texte: t } = brouillon.etape;
  if (!titre?.trim() || !t?.trim()) return message(T("ilManque", { quoi: T(titre?.trim() ? "champTexte" : "champTitreEtape") }), true);
  return travailler(T("releve"), async () => {
    const { commandes, gestes, outils, vue: camera } = await invoke("creer_etape");
    const ou = brouillon.etape.ou?.trim() || T("ouParDefaut");
    brouillon.etapes.push({ outils, camera, etape: { titre: saisi(titre), texte: saisi(t), ou: saisi(ou), ...(gestes.length ? { gestes } : {}), commandes } });
    brouillon.etape = {};
  });
}

function defaireEtape() {
  return travailler(T("patientez"), async () => {
    await invoke("creer_defaire");
    const e = brouillon.etapes.pop();
    if (e) brouillon.etape = { titre: texte(e.etape.titre), texte: texte(e.etape.texte), ou: texte(e.etape.ou) };
  });
}

function mesurerExercice() {
  return travailler(T("verification"), async () => {
    brouillon.controles = await invoke("creer_mesurer");
    vue = { ecran: "creerExercice" };
  });
}

function finirLecon() {
  if (!brouillon.exercice.enonce?.trim()) return message(T("ilManque", { quoi: T("champEnonce") }), true);
  return travailler(T("patientez"), async () => {
    const b = brouillon;
    const id = b.titre.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "lecon";
    const reussi = b.exercice.reussi?.trim();
    const lecon = {
      format: 1, id, solidcraft: version, ...(b.auteur.trim() ? { auteur: b.auteur.trim() } : {}), titre: saisi(b.titre), resume: saisi(b.resume),
      etapes: b.etapes.map((e) => e.etape), exercice: { enonce: saisi(b.exercice.enonce), controles: b.controles, ...(reussi ? { reussi: saisi(reussi) } : {}) },
    };
    const nom = await invoke("creer_enregistrer", { lecon, dossier: b.dossier || null });
    donnees = await invoke("charger");
    brouillon = null;
    sauverBrouillon(0);
    vue = { ecran: "presentation", lecon: donnees.lecons.find((l) => l.id === nom) };
  });
}

/** Un champ de saisie, qui garde son contenu dans `objet[cle]`. */
function champ(nom, objet, cle, lignes = 1) {
  const zone = creer(lignes > 1 ? "textarea" : "input", { value: objet[cle] ?? "", disabled: occupe, oninput: () => { objet[cle] = zone.value; sauverBrouillon(); } });
  if (lignes > 1) zone.rows = lignes;
  return creer("label", { className: "champ" }, T(nom), zone);
}

/** Ce que mesure un contrôle, en une ligne. */
function ditControle(c) {
  if (c.type === "dimensions") return T("mesure-dimensions", { v: c.valeurs.join(" × ") });
  if (c.type === "trous") return T("mesure-trous", { n: c.nombre, d: c.diametre });
  return T(`mesure-${c.type}`, { n: c.nombre ?? "", v: c.valeur ?? "" });
}

const enregistrer = () => invoke("enregistrer", { progression: donnees.progression });

async function charger() {
  donnees = await invoke("charger");
  brouillon ??= donnees.brouillon;
  langue = [donnees.progression.langue, navigator.language, navigator.language.split("-")[0]].find((l) => donnees.langues[l]) ?? "en";
  dessiner();
}

const bouton = (texte, action, principal = false) =>
  creer("button", { textContent: texte, onclick: action, disabled: occupe, className: principal ? "principal" : "" });

/** Les leçons par dossier, dans l'ordre ; celles posées en vrac à la fin. */
function rangees() {
  const groupes = Map.groupBy(donnees.lecons, (l) => l.dossier);
  const ordre = (d) => (d === null ? Infinity : donnees.dossiers[d]?.ordre ?? 1000);
  return [...groupes].sort(([a], [b]) => ordre(a) - ordre(b));
}

const PAGES = {
  liste() {
    const reussies = donnees.progression.reussies ?? [];
    const carteDe = (l) => {
      const carte = creer("button", { className: "lecon", disabled: occupe, onclick: () => { vue = { ecran: "presentation", lecon: l }; dessiner(); } },
        creer("b", { textContent: texte(l.titre) }), creer("span", { className: "doux", textContent: texte(l.resume) }), creer("div", { className: "doux", textContent: l.auteur ? T("par2", { auteur: l.auteur }) : "" }));
      if (reussies.includes(l.id)) carte.append(creer("div", { className: "faite", textContent: "✓ " + T("faite") }));
      return carte;
    };
    const groupes = rangees();
    const enCours = groupes.find(([, ls]) => ls.some((l) => !reussies.includes(l.id)))?.[0]; // ouvert d'office
    const cartes = groupes.map(([d, ls]) => {
      const nom = d === null ? T("autres") : donnees.dossiers[d] ? texte(donnees.dossiers[d].titre) : d;
      const faites = ls.filter((l) => reussies.includes(l.id)).length;
      const boite = creer("details", { className: "dossier", open: ouverts[d] ?? d === enCours },
        creer("summary", {}, creer("b", { textContent: nom }), creer("span", { className: faites === ls.length ? "faite" : "doux", textContent: `${faites} / ${ls.length}` })), ...ls.map(carteDe));
      boite.firstChild.onclick = () => { ouverts[d] = !boite.open; };
      return boite;
    });
    const page = [creer("p", { className: "doux", textContent: T("accueil") }), ...cartes];
    if (donnees.erreurs.length) {
      page.push(creer("p", { textContent: T("illisibles") }), creer("ul", { className: "doux" }, ...donnees.erreurs.map((e) => creer("li", { textContent: e }))));
    }
    return { page, actions: [bouton(T(brouillon ? "reprendre" : "creer"), creerLecon), bouton(T("dossier"), () => invoke("ouvrir_dossier").catch((e) => message(String(e), true))), bouton(T("relire"), charger)] };
  },

  creer() {
    const b = brouillon;
    const choix = creer("select", { disabled: occupe, onchange: () => { b.dossier = choix.value; sauverBrouillon(); } }, new Option(T("autres"), ""), ...Object.entries(donnees.dossiers).sort(([, x], [, y]) => x.ordre - y.ordre).map(([d, x]) => new Option(texte(x.titre), d)));
    choix.value = b.dossier;
    const page = [creer("h2", { textContent: T("creer") }), creer("p", { className: "doux", textContent: T("creerAide") }),
      champ("champTitre", b, "titre"), champ("champResume", b, "resume", 2), champ("champAuteur", b, "auteur"), creer("label", { className: "champ" }, T("champDossier"), choix)];
    return { page, actions: [boutonAbandonner(), bouton(T("creerCommencer"), commencerCreation, true)] };
  },

  creerEtape() {
    const b = brouillon;
    const page = [creer("h2", { textContent: T("creerNumero", { n: b.etapes.length + 1 }) }), creer("p", { textContent: T("creerEtapeAide") }),
      champ("champTitreEtape", b.etape, "titre"), champ("champTexte", b.etape, "texte", 3), champ("champOu", b.etape, "ou", 2)];
    if (b.etapes.length) {
      page.push(creer("h3", { textContent: T("etapesGardees") }), creer("ol", {}, ...b.etapes.map((e) =>
        creer("li", {}, texte(e.etape.titre), creer("div", { className: "doux", textContent: e.outils.join(", ") || T("sansOutil") })))));
    }
    const actions = [boutonAbandonner(), bouton(T("garder"), garderEtape, true)];
    if (b.etapes.length) actions.splice(1, 0, bouton(T("defaire"), defaireEtape), bouton(T("versExercice"), mesurerExercice));
    return { page, actions };
  },

  creerExercice() {
    const b = brouillon;
    const page = [creer("h2", { textContent: T("exercice") }), creer("p", { textContent: T("creerExerciceAide") }),
      creer("div", { className: "ou" }, creer("b", { textContent: T("controlesReleves") }), creer("ul", {}, ...b.controles.map((c) => creer("li", { textContent: ditControle(c) })))),
      champ("champEnonce", b.exercice, "enonce", 4), champ("champReussi", b.exercice, "reussi", 2)];
    return { page, actions: [bouton(T("precedent"), creerLecon), bouton(T("mesurer"), mesurerExercice), bouton(T("enregistrerLecon"), finirLecon, true)] };
  },

  presentation() {
    const l = vue.lecon;
    const page = [creer("h2", { textContent: texte(l.titre) }), creer("p", { textContent: texte(l.resume) }),
      creer("ol", {}, ...l.etapes.map((e) => creer("li", { textContent: texte(e.titre) })))];
    return { page, actions: [bouton(T("aMoi"), exercice), bouton(T("commencer"), () => jouer(0), true)] };
  },

  etape() {
    const { lecon: l, n } = vue;
    const e = l.etapes[n], total = l.etapes.length;
    const barre = creer("div");
    barre.style.width = `${((n + 1) / total) * 100}%`;
    const page = [creer("div", { className: "progres" }, barre), creer("span", { className: "doux", textContent: T("etape", { n: n + 1, total }) }),
      creer("h2", { textContent: texte(e.titre) }), creer("p", { textContent: texte(e.texte) }),
      creer("div", { className: "ou" }, creer("b", { textContent: T("ou") }), texte(e.ou))];
    if (version && version !== l.solidcraft) {
      page.push(creer("p", { className: "doux", textContent: T("pasTestee", { testee: l.solidcraft, v: version }) }));
    }
    if (vue.manque) page.push(creer("p", { className: "doux", textContent: `${T("manque")} (${vue.manque})` }));
    const suivant = autoActif() && encoreUneEtape() && !occupe ? bouton(T("pause"), () => regler("auto", false), true) : n + 1 < total ? bouton(T("suivant"), () => jouer(n + 1), true) : bouton(T("aMoi"), exercice, true);
    suivant.disabled ||= !!vue.incomplete; // étape en échec : la revoir ou revenir en arrière
    return { page, actions: [bouton(T("precedent"), precedent), bouton(T("revoir"), () => jouer(n)), suivant] };
  },

  exercice() {
    return { page: [creer("h2", { textContent: T("exercice") }), creer("p", { textContent: texte(vue.lecon.exercice.enonce) })], actions: actionsExercice() };
  },

  indice() {
    const e = vue.lecon.etapes[vue.n];
    const page = [creer("span", { className: "doux", textContent: T("indiceVu") }), creer("h2", { textContent: texte(e.titre) }), creer("div", { className: "ou" }, creer("b", { textContent: T("ou") }), texte(e.ou)),
      creer("div", { className: "ou" }, creer("b", { textContent: T("exercice") }), texte(vue.lecon.exercice.enonce))];
    return { page, actions: actionsExercice() };
  },

  bilan() {
    const { lecon: l, fautes } = vue;
    if (!fautes.length) {
      return { page: [creer("h2", { className: "reussi", textContent: T("reussi") }), creer("p", { textContent: texte(l.exercice.reussi ?? {}) })],
        actions: [bouton(T("verifier"), verifier), bouton(T("suite"), versListe, true)] };
    }
    const page = [creer("h2", { textContent: T("pasEncore") }), creer("ul", { className: "fautes" }, ...fautes.map((f) => creer("li", { textContent: T(f.code, f.valeurs) }))),
      creer("div", { className: "ou" }, creer("b", { textContent: T("exercice") }), texte(l.exercice.enonce))];
    return { page, actions: actionsExercice() };
  },
};

const actionsExercice = () => [bouton(T("indice"), indice), bouton(T("demo"), refaireDemo), bouton(T("recommencer"), exercice), bouton(T("verifier"), verifier, true)];

function dessiner() {
  document.documentElement.lang = langue;
  $("titre").textContent = T("appli");
  $("langue").replaceChildren(...Object.entries(donnees.langues).map(([code, t]) => new Option(t.nom ?? code, code, false, code === langue)));
  $("retour").textContent = T("retour");
  $("retour").hidden = vue.ecran === "liste";
  $("retour").disabled = occupe;
  const { page, actions } = PAGES[vue.ecran]();
  $("page").replaceChildren(...page);
  $("actions").replaceChildren(...actions);
  const bascule = (texte, active, action, disabled = false) => {
    const b = creer("button", { textContent: texte, onclick: action, disabled });
    b.setAttribute("aria-pressed", active);
    return b;
  };
  $("reglages").replaceChildren(T("vitesse"),
    ...Object.keys(VITESSES).map((v) => bascule(T(v), vitesse() === VITESSES[v], () => regler("vitesse", v), occupe)),
    bascule(T("auto"), autoActif(), () => regler("auto", !autoActif())),
    bascule((voixActive() ? "🔊 " : "🔇 ") + T("voix"), voixActive(), () => regler("voix", !voixActive())));
  dessinerEtat();
  lireEcran();
  if (brouillon) sauverBrouillon();
}

$("retour").onclick = versListe;
$("langue").onchange = () => {
  langue = $("langue").value;
  donnees.progression.langue = langue;
  message(null);
  dessiner();
  enregistrer().catch((e) => message(String(e), true));
};
speechSynthesis.getVoices(); // la liste se remplit après ce premier appel
charger().catch((e) => message(String(e), true));
