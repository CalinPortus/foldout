//! French catalogue.

use super::Catalogue;
use super::Key::*;

pub static CATALOGUE: Catalogue = Catalogue {
    code: "fr",
    name: "Français",
    // 0 and 1 are singular.
    plural: |n| usize::from(n > 1),
    group: '\u{202f}',
    typography,
    texts: &[
        // Window and top bar
        (AppName, "foldout"),
        (WindowTitle, "{title} – foldout"),
        (BarHome, "Accueil"),
        (BarHomeHint, "Retour à la liste des preuves"),
        (BarOpen, "Ouvrir…"),
        (BarOpenHint, "Ouvrir une autre preuve (fichier .db)"),
        (BarBackHint, "Sélection précédente (Alt+Gauche)"),
        (BarForwardHint, "Sélection suivante (Alt+Droite)"),
        (BarSearch, "Chercher"),
        (BarSearchKeys, "Ctrl+F"),
        (BarSearchHint, "Chercher un nom (Ctrl+F)"),
        (BarFit, "Tout voir"),
        (BarFitHint, "Montrer tout ce qui est déplié"),
        (BarFoldAll, "Tout replier"),
        (BarFoldAllHint, "Revenir au théorème principal seul"),
        (BarUnfoldAll, "Tout déplier ({n})"),
        (
            BarUnfoldAllHint,
            "Montrer toutes les étapes de la preuve, sur {n} niveau sous le théorème principal. La bibliothèque Lean reste repliée.|Montrer toutes les étapes de la preuve, sur {n} niveaux sous le théorème principal. La bibliothèque Lean reste repliée.",
        ),
        (BarLanguageHint, "Langue de l'interface et des lectures"),
        (BarPanelHint, "Montrer ou cacher les listes"),
        (CountSteps, "{n} étape|{n} étapes"),
        (InfoFile, "Fichier : {path}"),
        (InfoLean, "Compilé avec Lean {version}"),
        (InfoSource, "Origine : {url}"),
        (InfoLicense, "Licence : {name}"),
        (
            InfoLibrary,
            "plus {n} élément de la bibliothèque Lean|plus {n} éléments de la bibliothèque Lean",
        ),
        // Start screen
        (
            StartTagline,
            "Déplier une preuve géante, une étape à la fois",
        ),
        (
            StartIntro,
            "Lean est un programme qui vérifie des preuves mathématiques, parfois longues de milliers d'étapes que personne ne lit en entier. foldout s'ouvre sur le théorème principal : il suffit de déplier le chemin qui vous intéresse.",
        ),
        (StartSamples, "Choisir une preuve"),
        (StartNone, "Aucune preuve trouvée à côté du programme."),
        (StartOpen, "Ouvrir un fichier…"),
        (StartDrop, "ou déposer un fichier .db dans cette fenêtre"),
        (StartDropNow, "Relâcher pour ouvrir le fichier"),
        (StartLooking, "Recherche de preuves…"),
        (StartBroken, "Ce fichier ne peut pas être ouvert"),
        (StartVersion, "Format non pris en charge"),
        (DialogTitle, "Ouvrir une preuve"),
        (DialogFilter, "Preuve foldout"),
        (DialogAll, "Tous les fichiers"),
        (DialogSaveTitle, "Enregistrer l'objet"),
        // Errors
        (ErrorTitle, "Impossible d'ouvrir ce fichier"),
        (
            ErrorNotFound,
            "Le fichier est introuvable, ou cet ordinateur n'y a pas accès.",
        ),
        (
            ErrorNotDatabase,
            "Ce n'est pas un fichier de preuve. foldout ouvre les fichiers .db écrits par la commande « foldout import ».",
        ),
        (
            ErrorNotAtlas,
            "Cette base de données n'a pas été écrite par foldout : il lui manque la table « {table} ».",
        ),
        (
            ErrorNoVersion,
            "Ce fichier n'indique pas la version de son format.",
        ),
        (
            ErrorVersion,
            "Ce fichier utilise la version {found} du format, et ce programme lit la version {expected}. Il faut une version du programme qui corresponde, ou importer la preuve à nouveau.",
        ),
        (ErrorEmpty, "Ce fichier ne contient aucune étape de preuve."),
        (
            ErrorDamaged,
            "Ce fichier est abîmé ou incomplet. Le copier à nouveau.",
        ),
        (
            ErrorUnsaved,
            "Les dernières modifications de ce fichier sont peut-être encore dans un autre, « {name} », que foldout ne lit pas. Fermer le programme qui modifie la preuve, puis réessayer.",
        ),
        (
            ErrorRead,
            "La lecture du fichier a échoué.\nDétail technique : {detail}",
        ),
        (
            ErrorQuery,
            "Une partie du fichier n'a pas pu être lue.\nDétail technique : {detail}",
        ),
        (ErrorSaveTitle, "Impossible d'enregistrer ce fichier"),
        (ErrorSave, "Choisir un autre dossier, ou un autre nom.\nDétail technique : {detail}"),
        (ErrorPanicTitle, "foldout s'est arrêté"),
        (
            ErrorPanic,
            "Une erreur imprévue a arrêté le programme. Le fichier ouvert n'a pas été modifié.\n\nTexte à joindre pour signaler le problème :\n\n{detail}",
        ),
        (
            ErrorWindow,
            "La fenêtre n'a pas pu être créée. Le pilote graphique est peut-être absent ou trop ancien.\n\n{detail}",
        ),
        (Close, "Fermer"),
        // Kinds
        (KindTheorem, "Théorème"),
        (KindDefinition, "Définition"),
        (KindAbbreviation, "Abréviation"),
        (KindStructure, "Structure"),
        (KindClass, "Classe"),
        (KindInstance, "Instance"),
        (KindProvedInstance, "Théorème (instance)"),
        (KindInductive, "Type inductif"),
        (KindConstructor, "Constructeur"),
        (KindRecursor, "Principe de récurrence"),
        (KindOpaque, "Définition opaque"),
        (KindAxiom, "Axiome"),
        (KindQuotient, "Primitive de quotient"),
        (KindOther, "Déclaration"),
        (KindMain, "Théorème principal"),
        (
            HintAbbreviation,
            "Un nom court pour une expression plus longue.",
        ),
        (
            HintStructure,
            "Des données, des conditions, ou les deux, réunies sous un seul nom.",
        ),
        (
            HintClass,
            "Une liste d'opérations, de règles ou de propriétés, que Lean sait retrouver seul.",
        ),
        (
            HintInstance,
            "Donne à Lean une opération ou une propriété, qu'il retrouve ensuite seul. Rarement utile pour comprendre la preuve.",
        ),
        (
            HintInductive,
            "Une sorte d'objet ou une propriété, décrite par toutes les façons de l'obtenir.",
        ),
        (
            HintConstructor,
            "Une façon d'obtenir un objet d'une sorte donnée, ou une propriété.",
        ),
        (
            HintRecursor,
            "La règle qui permet de raisonner par récurrence, ou cas par cas, sur une sorte d'objet ou une propriété.",
        ),
        (HintOpaque, "Une définition dont Lean cache le contenu."),
        (HintAxiom, "Un énoncé admis sans preuve."),
        (
            HintQuotient,
            "Une brique de base de Lean, qui regroupe des objets tenus pour égaux.",
        ),
        // Canvas
        (NodeOwn, "{n} étape dédiée|{n} étapes dédiées"),
        (NodeMore, "+ {n} autre|+ {n} autres"),
        (NodeMoreHint, "Montrer la suite"),
        (NodeLibrary, "Bibliothèque : {n}"),
        (
            NodeLibraryHint,
            "Ce que cette étape emprunte à la bibliothèque Lean. Cliquer pour en voir la liste.",
        ),
        (NodeUnfold, "Déplier : montrer ce qui est utilisé"),
        (NodeFold, "Replier"),
        (
            NodeOwnHint,
            "{n} étape dédiée : elle ne sert à rien d'autre dans cette preuve|{n} étapes dédiées : elles ne servent à rien d'autre dans cette preuve",
        ),
        (
            CanvasStart,
            "Cliquer sur le + pour voir sur quoi ce théorème repose",
        ),
        (
            CanvasHelp,
            "Cliquer sur une étape pour la lire, sur son + pour la déplier · Glisser pour se déplacer · Molette pour zoomer",
        ),
        (TrailHint, "Revenir à cette étape"),
        (
            CanvasNoRoot,
            "Ce fichier n'indique aucun théorème principal.\nChoisir une entrée dans les listes de gauche, ou chercher un nom avec Ctrl+F.",
        ),
        (LegendTitle, "Légende"),
        (LegendTheorem, "Théorème : un énoncé démontré"),
        (LegendDefinition, "Définition : le sens exact d'une notion"),
        (
            LegendType,
            "Structure ou type : une sorte d'objet ou une propriété",
        ),
        (LegendAxiom, "Axiome : admis sans preuve"),
        (LegendLibrary, "Bibliothèque : déjà connu, non déplié"),
        (LegendTypeShort, "Structure ou type"),
        (LegendLibraryShort, "Bibliothèque"),
        (
            LegendSheets,
            "Feuilles derrière : étapes dédiées, qui ne servent à rien d'autre dans cette preuve. Plus il y a de feuilles, plus ces étapes sont nombreuses",
        ),
        (LegendUsed, "Grande marque : beaucoup d'étapes l'utilisent"),
        (
            LegendWide,
            "Lien épais : apporte beaucoup d'étapes dédiées. Seul le premier lien vers une étape est épais",
        ),
        (
            LegendPale,
            "Pâle : aucun lien avec l'étape sélectionnée, de près ou de loin. Cliquer dans le vide pour tout revoir",
        ),
        (
            LegendMap,
            "Carte à droite, quand le graphe est trop grand et la fenêtre assez large. Marques : les étapes les plus utilisées, et les théorèmes qui rassemblent le plus d'étapes. Cadre : ce qui est à l'écran. Point : l'étape sélectionnée",
        ),
        (
            MapHint,
            "Tout ce qui est déplié. Cliquer ou glisser pour y aller. Les marques sont les étapes les plus utilisées et les théorèmes qui rassemblent le plus d'étapes : un clic les ouvre.",
        ),
        (LegendBack, "Pointillés : lien vers une étape déjà montrée"),
        (LegendMain, "Double bordure : théorème principal"),
        // Details panel
        (DetailsEmpty, "Sélectionner une étape pour la lire ici."),
        (DetailsLibrary, "{kind} de la bibliothèque Lean"),
        (
            DetailsLibraryStop,
            "foldout s'arrête ici : cette partie de la bibliothèque Lean est déjà connue et vérifiée, et n'est pas dépliée.",
        ),
        (
            DetailsConstructor,
            "Fait partie de la définition de {name}.",
        ),
        (DetailsPlace, "Module {module}, ligne {line}"),
        (DetailsPlaceNoLine, "Module {module}"),
        (DetailsPlaceHint, "Un module est un fichier Lean."),
        (
            DetailsApart,
            "Le théorème principal ne repose pas sur cette étape : elle est montrée à part.",
        ),
        (AboutTitle, "Ce que montre cette preuve"),
        (
            AboutNote,
            "Présentation rédigée à part, que Lean ne vérifie pas.",
        ),
        (
            StatementReference,
            "L'énoncé Lean ci-dessous fait référence.",
        ),
        (ReadingTitle, "Lecture"),
        (
            ReadingAuto,
            "Lecture automatique, faite par des règles fixes.",
        ),
        (ReadingModel, "Lecture écrite par un modèle de langue."),
        (ReadingHuman, "Lecture écrite par une personne."),
        (ReadingReviewed, "Relecture : {name}."),
        (
            ReadingOther,
            "Pas de lecture en français ici. Langue affichée : {lang}.",
        ),
        (TermsTitle, "Ce que les termes veulent dire"),
        (ListNoReading, "Pas de lecture automatique ici."),
        (TermsHint, "Définitions sur lesquelles l'énoncé repose."),
        (
            LibraryDocNote,
            "Commentaire de la bibliothèque, en anglais.",
        ),
        (SignsTitle, "Signes"),
        (
            SignsHint,
            "Pour chaque signe : son nom dans Lean, puis une explication quand il y en a une. Les textes en anglais viennent de la bibliothèque.",
        ),
        (SignName, "Nom dans Lean : {name}"),
        (
            SignSubset,
            "Inclusion : tout élément de la partie de gauche est aussi dans celle de droite.",
        ),
        (
            SignStrictSubset,
            "Inclusion stricte : tout élément de la partie de gauche est aussi dans celle de droite, et les deux parties sont différentes.",
        ),
        (
            SignSuperset,
            "Inclusion, lue de droite à gauche : tout élément de la partie de droite est aussi dans celle de gauche.",
        ),
        (
            SignStrictSuperset,
            "Inclusion stricte, lue de droite à gauche : tout élément de la partie de droite est aussi dans celle de gauche, et les deux parties sont différentes.",
        ),
        (
            SignJoin,
            "Le plus petit élément supérieur ou égal aux deux. Pour deux sous-espaces : le plus petit sous-espace qui contient les deux.",
        ),
        (
            SignMeet,
            "Le plus grand élément inférieur ou égal aux deux. Pour deux sous-espaces : leur intersection.",
        ),
        (
            SignNotMember,
            "N'est pas un élément de : x ∉ s dit que x n'est pas dans s.",
        ),
        (SignFinValue, "Le même nombre, vu comme un entier naturel."),
        (
            SignMatrix,
            "Une matrice, écrite ligne par ligne. Un point-virgule sépare deux lignes.",
        ),
        (
            SignVector,
            "Les valeurs écrites entre les crochets, dans cet ordre : les coordonnées d'un vecteur, par exemple.",
        ),
        (
            SignSet,
            "L'ensemble des éléments écrits entre les accolades.",
        ),
        (
            SignList,
            "La liste des éléments écrits entre les crochets, dans cet ordre.",
        ),
        (ConditionName, "Nom d'une condition."),
        (
            ConditionHint,
            "Nom d'une condition : une preuve la cite par ce nom.",
        ),
        (
            ConditionHintH,
            "Nom d'une condition : une preuve la cite par ce nom. Par usage, la lettre h est mise pour « hypothèse ».",
        ),
        (TermsVia, "dans {name}"),
        (TermsValue, "Définition :"),
        (
            TermsMore,
            "Expliquer {n} terme de plus|Expliquer {n} termes de plus",
        ),
        (
            TermsMoreOf,
            "Expliquer {n} terme de plus (il en reste {left})|Expliquer {n} termes de plus (il en reste {left})",
        ),
        (
            TermsMoreOfMany,
            "Expliquer {n} terme de plus (il en reste plus de {left})|Expliquer {n} termes de plus (il en reste plus de {left})",
        ),
        (
            TermsCut,
            "La liste s'arrête ici : d'autres définitions ne sont pas montrées.",
        ),
        (StatementTitle, "Énoncé Lean"),
        (
            StatementNone,
            "L'énoncé n'est pas enregistré dans ce fichier.",
        ),
        (BodyTitle, "Définition Lean"),
        (DocTitle, "Commentaire d'origine"),
        (FileTitle, "Explication en tête du fichier"),
        (
            FileNote,
            "Ce texte est livré avec la preuve. Il porte sur tout le fichier, pas seulement sur cette étape. Lean ne le vérifie pas.",
        ),
        (
            FileMore,
            "Tout lire ({n} mot)|Tout lire ({n} mots)",
        ),
        (
            FileCut,
            "Début seulement : la copie complète contient toute l'explication.",
        ),
        (SourceTitle, "Code source Lean"),
        (Copy, "Copier"),
        (Copied, "Copié"),
        (CopyHint, "Copier l'énoncé"),
        (CopySheet, "Copier la fiche…"),
        (
            CopySheetHint,
            "Copier cette fiche en Markdown : du texte simple qui garde les titres et les listes",
        ),
        (CopyProof, "Vu dans la preuve : {title}"),
        (CopySections, "Sections"),
        (CopyTickAll, "Tout cocher"),
        (CopyTickNone, "Tout décocher"),
        (CopyDetail, "Niveau de détail"),
        (CopyShort, "Abrégé"),
        (
            CopyShortHint,
            "Les longues listes (termes expliqués, Utilise, Utilisé par) s'arrêtent après les premiers éléments, et la copie dit combien il en reste. L'explication du fichier s'arrête après son début. Les textes Lean sont entiers.",
        ),
        (CopyFull, "Complet"),
        (
            CopyFullHint,
            "Les listes sont entières, bibliothèque comprise. Seuls les termes expliqués s'arrêtent à {n}. Le texte peut être très long.",
        ),
        (CopyNow, "Copier en Markdown"),
        (
            CopyNowHint,
            "Le Markdown est du texte simple qui garde les titres et les listes. À coller dans un message ou une note.",
        ),
        (
            CopyLeft,
            "Liste abrégée : il en reste {n}.|Liste abrégée : il en reste {n}.",
        ),
        (
            CopyTermsLeft,
            "{n} autre terme n'est pas expliqué ici.|{n} autres termes ne sont pas expliqués ici.",
        ),
        (
            CopyTermsLeftOfMany,
            "Plus de {n} autre terme n'est pas expliqué ici.|Plus de {n} autres termes ne sont pas expliqués ici.",
        ),
        (ObjectExport, "Exporter l'objet…"),
        (ObjectExportHint, "Enregistrer un fichier avec tout ce qui concerne cette définition : ses règles, son vocabulaire, ses théorèmes, et là où elle sert. À lire, ou à donner à une IA."),
        (ObjectTitle, "L'objet entier"),
        (ObjectNames, "Rassemblé par un programme, sans tri. Les noms ci-dessous commencent par {name}, sous-entendu, sauf dans la dernière section."),
        (ObjectTodo, "Pour en tirer une fiche lisible :"),
        (ObjectTodoRules, "Dire en une phrase simple ce qu'est l'objet, puis chacune de ses règles."),
        (ObjectTodoSort, "Trier les théorèmes : évidents d'après les définitions, ou moins évidents. Pour le second groupe, écrire l'idée de la preuve."),
        (ObjectTodoMain, "Repérer les résultats principaux, parmi les théorèmes et dans la dernière section. Dire aussi ce qu'ils ne disent pas."),
        (ObjectTodoCheck, "Comparer chaque phrase avec son texte Lean."),
        (ObjectParts, "De quoi il est fait"),
        (ObjectRules, "Ses règles"),
        (ObjectRulesHint, "Conditions écrites dans la définition, ou dans une structure sous son nom. Lean les range parmi les théorèmes, mais elles sont ici exigées, pas démontrées."),
        (ObjectVocabulary, "Son vocabulaire"),
        (ObjectVocabularyHint, "Définitions sous son nom, les plus utilisées d'abord. Certaines contiennent un résultat, par exemple une correspondance entre deux objets."),
        (ObjectTheorems, "Ses théorèmes"),
        (ObjectLines, "{n} ligne dans le fichier|{n} lignes dans le fichier"),
        (ObjectFiles, "Théorèmes dont l'énoncé le nomme, par fichier"),
        (ObjectFilesTotal, "{n} théorème en tout.|{n} théorèmes en tout."),
        (ObjectUsers, "Où il sert"),
        (ObjectUsersHint, "Étapes hors de son nom qui l'utilisent, lui ou ce qui est sous son nom. Celles qui ont le plus d'étapes dédiées viennent en premier."),
        (
            ShowAll,
            "Tout afficher ({n} caractère)|Tout afficher ({n} caractères)",
        ),
        (ShowLess, "Réduire"),
        (PlaceTitle, "Place dans la preuve"),
        (PlaceMain, "C'est le but de la preuve."),
        (
            PlaceDownstream,
            "{n} étape repose dessus, directement ou non.|{n} étapes reposent dessus, directement ou non.",
        ),
        (
            PlaceOwn,
            "{n} étape lui est dédiée : elle ne sert à rien d'autre dans cette preuve.|{n} étapes lui sont dédiées : elles ne servent à rien d'autre dans cette preuve.",
        ),
        (
            PlaceUpstream,
            "Repose sur {n} étape, directement ou non.|Repose sur {n} étapes, directement ou non.",
        ),
        (TwinTitle, "Déjà dans la bibliothèque"),
        (
            TwinBody,
            "La bibliothèque Lean contient déjà exactement cet énoncé, sous le nom :",
        ),
        (
            TwinAdvice,
            "On peut le tenir pour connu et passer ce qu'il déplie.",
        ),
        (
            TwinOther,
            "Une autre bibliothèque Lean, {library}, contient déjà exactement cet énoncé, sous le nom :",
        ),
        (
            TwinOtherAdvice,
            "foldout n'a pas vérifié que sa démonstration y est complète.",
        ),
        (AxiomsTitle, "Axiomes utilisés"),
        (AxiomsNone, "Aucun."),
        (
            AxiomsUnknown,
            "Ce fichier ne dit pas quels axiomes la preuve utilise.",
        ),
        (
            AxiomsUsual,
            "Rien d'inhabituel : ce sont les axiomes standards de Lean, sur lesquels repose presque toute sa bibliothèque.",
        ),
        (
            AxiomsStandard,
            "propext, Classical.choice et Quot.sound sont les trois axiomes standards de Lean : presque toute sa bibliothèque repose dessus.",
        ),
        (
            AxiomsSorry,
            "Cette preuve n'est pas terminée. Elle utilise sorryAx, que Lean met à la place d'une preuve manquante.",
        ),
        (
            AxiomsOther,
            "Cette preuve repose sur un axiome qui n'est pas standard. Elle demande de l'admettre sans preuve : {names}.|Cette preuve repose sur {n} axiomes qui ne sont pas standards. Elle demande de les admettre sans preuve : {names}.",
        ),
        (UsesTitle, "Utilise"),
        (UsedByTitle, "Utilisé par"),
        (
            ListLibrary,
            "Bibliothèque Lean : {n} élément|Bibliothèque Lean : {n} éléments",
        ),
        (ListMore, "Afficher {n} de plus|Afficher {n} de plus"),
        (ListInStatement, "dans l'énoncé"),
        (
            ListInStatementHint,
            "L'énoncé lui-même en parle : à lire d'abord pour comprendre l'énoncé.",
        ),
        (TagLibrary, "bibliothèque"),
        // Lists on the left
        (WayOutline, "Plan"),
        (
            WayOutlineHelp,
            "Les plus grandes parties d'abord. Le nombre compte les étapes dédiées : celles qui, dans cette preuve, ne servent qu'à cette entrée. Elles sont rangées dessous.",
        ),
        (WayBackbone, "Ossature"),
        (
            WayBackboneHelp,
            "Les théorèmes seuls, sans les définitions ni les conditions qu'elles exigent. Ceux qui ont le plus d'étapes dédiées dessinent les grandes parties de la preuve.",
        ),
        (
            WayLinksHelp,
            "Les théorèmes qui disent « si A est vrai, alors B est vrai », où A et B portent un nom et ne dépendent d'aucune variable. Ils montrent comment les grandes parties s'enchaînent.",
        ),
        (
            WayLinksEmpty,
            "Aucun théorème de cette preuve ne relie deux énoncés qui portent un nom et ne dépendent d'aucune variable. C'est courant : cela dépend de la façon dont la preuve est écrite.",
        ),
        (
            WayLinksUnknown,
            "Ce fichier ne permet pas de reconnaître ces théorèmes : le détail des énoncés n'y est pas.",
        ),
        (
            WayBricksHelp,
            "Les théorèmes qui, dans cette preuve, ne reposent que sur des définitions et leurs conditions : la base des autres.",
        ),
        (WayOutOfLimits, "Aucun théorème ne respecte ces limites."),
        (PartAll, "Tous"),
        (PartLinks, "Si A, alors B"),
        (PartBricks, "Briques"),
        (OrderBy, "Trier par"),
        (OrderOwn, "étapes dédiées"),
        (OrderServes, "étapes servies"),
        (OrderRests, "étapes requises"),
        (LeastNone, "sans minimum"),
        (LeastSome, "au moins {n}|au moins {n}"),
        (LeastHint, "Cacher les théorèmes sous ce nombre"),
        (MostTitle, "Repose sur"),
        (MostNone, "sans maximum"),
        (MostSome, "au plus {n}|au plus {n}"),
        (
            MostHint,
            "Cacher les théorèmes qui reposent sur plus d'étapes : ceux qui restent demandent moins de lecture",
        ),
        (CountTheorems, "{n} théorème|{n} théorèmes"),
        (WayPivotal, "Étapes clés"),
        (
            WayPivotalHelp,
            "Les carrefours de la preuve : les résultats qui se trouvent le plus souvent sur le chemin le plus court entre deux étapes.",
        ),
        (
            WayPivotalFallback,
            "Les résultats sur lesquels reposent le plus d'étapes.",
        ),
        (WayDefinitions, "Définitions"),
        (
            WayDefinitionsHelp,
            "Les définitions que l'on peut déplier, les plus utilisées d'abord.",
        ),
        (WayTwins, "Déjà dans la bibliothèque"),
        (
            WayTwinsHelp,
            "Les théorèmes dont une bibliothèque Lean contient déjà exactement l'énoncé. La fiche de chacun la nomme.",
        ),
        (
            WayTwinsEmpty,
            "Rien ici, et ce n'est pas un problème.\n\nCette liste signale les théorèmes dont foldout a retrouvé l'énoncé dans la bibliothèque Lean, sous un autre nom : on peut les passer sans rien perdre.\n\nfoldout n'en a retrouvé aucun dans cette preuve. Il ne repère pas un énoncé équivalent mais écrit autrement. Quand la preuve vient elle-même de la bibliothèque, il ne la compare pas à la partie d'où elle vient.",
        ),
        (
            WayTwinsUnknown,
            "Ce fichier ne permet pas de comparer les énoncés avec la bibliothèque.",
        ),
        (WayEmpty, "Rien à montrer ici."),
        (WayLoading, "Chargement…"),
        (
            WayTruncated,
            "Le premier élément sur {total} ({n}).|Les {n} premiers éléments sur {total}.",
        ),
        (RowUsedBy, "{n} étape l'utilise|{n} étapes l'utilisent"),
        (RowServes, "sert à {n} étape|sert à {n} étapes"),
        (RowRests, "repose sur {n}"),
        // Search
        (SearchHint, "Nom, ou partie d'un nom"),
        (SearchNone, "Aucun nom ne contient « {text} »."),
        (SearchCount, "{n} nom|{n} noms"),
        (SearchCountMany, "Plus de {n} nom|Plus de {n} noms"),
        (
            SearchShown,
            "{count}, le premier est affiché|{count}, les {n} premiers sont affichés",
        ),
        (SearchHelp, "Entrée pour ouvrir · Échap pour fermer"),
    ],
};

/// No-break spaces around double punctuation and guillemets, curly apostrophes.
fn typography(text: &str) -> String {
    text.replace(" :", "\u{a0}:")
        .replace(" ;", "\u{202f};")
        .replace(" !", "\u{202f}!")
        .replace(" ?", "\u{202f}?")
        .replace("« ", "«\u{a0}")
        .replace(" »", "\u{a0}»")
        .replace('\'', "’")
}
