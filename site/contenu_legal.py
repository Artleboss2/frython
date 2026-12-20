# -*- coding: utf-8 -*-
"""Contenu des pages légales, de sécurité et d'accessibilité."""
from site_core import code_block, callout, table, e, icon, REPO, ISSUES, RELEASES, VERSION, LASTMOD

LICENSE_TEXT = """MIT License

Copyright (c) 2025 Arthur Godart

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."""


def S(anchor, title, html):
    return {"id": anchor, "title": title, "html": html}


def L(path, title, desc, summary, sections, active="legal", eyebrow="Légal"):
    return {
        "path": path,
        "title": title,
        "desc": desc,
        "summary": summary,
        "sections": sections,
        "active": active,
        "eyebrow": eyebrow,
    }


PAGES = []

# ---------------------------------------------------------------------------
# L1 — Mentions légales
# ---------------------------------------------------------------------------
PAGES.append(L(
    "legal/notice/",
    "Mentions légales",
    "Mentions légales du site officiel Frython : éditeur, hébergement, propriété intellectuelle, responsabilité et contact.",
    None,
    [
        S("editeur", "1. Éditeur du site", f"""
<p>Le site officiel Frython, accessible à l'adresse <a href="https://frython.vercel.app/">frython.vercel.app</a> (miroir : <a href="https://artleboss2.github.io/frython/">artleboss2.github.io/frython/</a>), est édité dans le cadre du projet open source <strong>Frython</strong>.</p>
<ul>
  <li><strong>Éditeur :</strong> Arthur Godart (pseudonyme GitHub : <a href="https://github.com/Artleboss2" target="_blank" rel="noopener">Artleboss2</a>), développeur et mainteneur du projet, agissant à titre personnel.</li>
  <li><strong>Forme juridique :</strong> aucun société, association ou fondation n'a été constituée à ce jour pour porter le projet. Frython est un projet open source individuel, publié sous licence MIT.</li>
  <li><strong>Siège social :</strong> aucun siège social professionnel n'est publié à ce jour. Le projet n'exerce pas d'activité commerciale sur ce site.</li>
  <li><strong>Directeur de la publication :</strong> Arthur Godart.</li>
  <li><strong>Contact officiel :</strong> les échanges publics et les demandes officielles passent par les <a href="{ISSUES}" target="_blank" rel="noopener">issues GitHub du dépôt Artleboss2/frython</a>. Aucune adresse e-mail dédiée (par exemple <code>legal@frython.dev</code>) n'est ouverte à ce jour : n'envoyez aucune information confidentielle dans une issue publique.</li>
</ul>
<p>Le nom de domaine <code>frython.dev</code> n'est pas exploité par le projet pour ce site. Toute adresse présentée comme officielle sur un autre domaine doit être vérifiée auprès du dépôt GitHub.</p>
"""),
        S("hebergement", "2. Hébergement", """
<p>Le site est un ensemble de pages statiques hébergé principalement par <strong>Vercel, Inc.</strong> et en miroir par <strong>GitHub Pages</strong>, un service de GitHub, Inc. :</p>
<ul>
  <li><strong>Hébergeur principal :</strong> Vercel, Inc., 440 N Barranca Ave #4133, Covina, CA 91723, États-Unis.</li>
  <li><strong>Site de l'hébergeur principal :</strong> <a href="https://vercel.com" target="_blank" rel="noopener">vercel.com</a> — politique de confidentialité : <a href="https://vercel.com/legal/privacy-policy" target="_blank" rel="noopener">Vercel Privacy Policy</a>.</li>
  <li><strong>Hébergeur miroir :</strong> GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, États-Unis — <a href="https://github.com" target="_blank" rel="noopener">github.com</a> — politique de confidentialité : <a href="https://docs.github.com/fr/site-policy/privacy-policies/github-general-privacy-statement" target="_blank" rel="noopener">GitHub General Privacy Statement</a>.</li>
  <li><strong>Code source du site :</strong> le dossier <code>docs/</code> du dépôt <a href="{REPO}" target="_blank" rel="noopener">Artleboss2/frython</a>, servi depuis la branche <code>main</code> par Vercel et par GitHub Pages.</li>
</ul>
<p><strong>Registre de packages :</strong> aucun serveur de registre communautaire n'est en production à ce jour. Les binaires et sources du langage sont distribués via <a href="{RELEASES}" target="_blank" rel="noopener">GitHub Releases</a>, hébergé par GitHub, Inc. Lorsqu'un registre sera ouvert, la présente section identifiera précisément son hébergeur et les éventuels sous-traitants.</p>
""".replace("{REPO}", REPO).replace("{RELEASES}", RELEASES)),
        S("propriete", "3. Propriété intellectuelle", """
<p>Le code source du compilateur Frython, de sa bibliothèque standard et des scripts du site est publié sous <a href="../license/">licence MIT</a> : il peut être utilisé, modifié et redistribué dans les conditions de cette licence, notamment la conservation de la mention de droit d'auteur.</p>
<p>Les éléments distincts du code source open source — nom « Frython », logo (coq et baguette), favicons, image de partage social, charte graphique « Bleu Nuit &amp; Champagne », textes éditoriaux, articles du blog et mise en page du site — restent protégés par le droit d'auteur et les droits sur les signes distinctifs. Leur utilisation est encadrée par la <a href="../trademarks/">politique de marque</a>. Les polices de caractères auto-hébergées (Space Grotesk, Inter, JetBrains Mono) sont distribuées sous licence SIL Open Font License 1.1 ; les crédits figurent dans le fichier <a href="../../NOTICE.txt">NOTICE.txt</a>.</p>
<p>Les marques et logos de tiers cités sur le site (GitHub, Rust, CPython, Python, Inno Setup, etc.) appartiennent à leurs propriétaires respectifs et ne sont mentionnés qu'à titre informatif ou descriptif.</p>
"""),
        S("responsabilite", "4. Responsabilité et liens externes", """
<p>Les informations publiées sur ce site sont fournies à titre documentaire et peuvent évoluer sans préavis. Malgré le soin apporté à leur rédaction, l'éditeur ne peut garantir l'absence d'erreur, d'omission ou d'obsolescence, notamment concernant les mesures de performances qui dépendent de la machine et de la charge.</p>
<p>Le site comporte des liens vers des ressources externes (GitHub, documentation Rust, Vercel, GitHub Pages, etc.). L'éditeur n'exerce aucun contrôle sur ces contenus tiers et décline toute responsabilité quant à leur disponibilité, leur exactitude ou leur politique de confidentialité. L'ouverture d'un lien externe se fait sous la responsabilité de l'utilisateur.</p>
<p>L'utilisation des binaires téléchargés et du code source s'effectue dans les conditions de la licence MIT, qui exclut toute garantie. Voir aussi les <a href="../terms/">conditions d'utilisation</a>.</p>
"""),
        S("contact-legal", "5. Contact légal", """
<p>Pour toute notification officielle relative au site, à un contenu éditorial ou à un droit de propriété intellectuelle, ouvrez une demande sur les <a href="{ISSUES}" target="_blank" rel="noopener">issues GitHub</a> du dépôt en indiquant clairement l'objet (par exemple « Demande légale ») et en évitant d'y publier des données personnelles sensibles. Pour un contenu hébergé sur GitHub lui-même, utilisez les procédures officielles de GitHub décrites dans la page <a href="../dmca/">Retrait pour droit d'auteur (DMCA)</a>.</p>
<p>Aucune adresse e-mail dédiée n'est actuellement publiée. Cette page sera mise à jour si une entité juridique ou un canal dédié est créé.</p>
""".replace("{ISSUES}", ISSUES)),
    ],
))

# ---------------------------------------------------------------------------
# L2 — Confidentialité
# ---------------------------------------------------------------------------
PAGES.append(L(
    "legal/privacy/",
    "Politique de confidentialité",
    "Politique de confidentialité de Frython : données traitées, Playground exécuté dans le navigateur, stockage local, droits RGPD, Loi 25 et CCPA.",
    """<h2>Résumé en langage simple</h2>
<p>Ce site est constitué de pages statiques. Nous n'avons ni compte utilisateur, ni base de données, ni outil d'analyse d'audience, ni newsletter, ni régie publicitaire. Le Playground exécute votre code <strong>dans votre navigateur</strong> : le code n'est envoyé à aucun serveur. Seules quelques préférences (code du Playground, système choisi) peuvent être enregistrées dans le <code>localStorage</code> de votre navigateur, et vous pouvez les effacer à tout moment. Les hébergeurs Vercel et GitHub Pages reçoivent des journaux techniques (adresse IP, agent utilisateur) pour la sécurité et la livraison du site, selon leurs propres politiques.</p>""",
    [
        S("donnees", "1. Données collectées", f"""
<h3>Site vitrine et documentation</h3>
<p>Nous ne collectons aucune donnée personnelle via un formulaire, un compte ou un traceur. Le site ne dépose aucun cookie et n'utilise aucun outil de mesure d'audience. Comme tout site hébergé, l'hébergeur principal <strong>Vercel, Inc.</strong> et l'hébergeur miroir <strong>GitHub Pages</strong> peuvent journaliser automatiquement des données techniques (adresse IP, date et heure, page demandée, agent utilisateur, référent) pour assurer la sécurité, la prévention des abus et la disponibilité du service. Ces journaux relèvent des politiques de confidentialité de Vercel, Inc. et de GitHub, Inc.</p>
<p>Le compteur d'étoiles de la barre de navigation interroge l'API publique de GitHub (<code>api.github.com</code>) depuis votre navigateur ; cette requête transmet votre adresse IP à GitHub. Le résultat est mis en cache pour la session uniquement (<code>sessionStorage</code>).</p>
<h3>Playground</h3>
<p>Le Playground est une démonstration exécutée intégralement côté client par un interpréteur JavaScript. <strong>Le code que vous saisissez n'est jamais envoyé à un serveur Frython</strong> et n'est conservé dans aucune base de données. Les exemples et le code source du Playground sont téléchargés comme des fichiers statiques. Si la préférence locale est activée (par défaut), votre dernier code est enregistré dans le <code>localStorage</code> de votre navigateur sous la clé <code>frython_playground_code</code> ; il reste sur votre appareil jusqu'à ce que vous l'effaciez. Le bouton « Partager » encode le code dans le fragment d'URL (<code>#code=…</code>) : ce fragment n'est pas envoyé au serveur par le navigateur, mais il figure dans l'historique local et dans tout lien que vous copiez et transmettez vous-même.</p>
<h3>Registre de packages</h3>
<p>Le registre communautaire <strong>n'est pas encore ouvert</strong> : aucun compte développeur, aucune publication ni aucun formulaire de paquet ne sont proposés. Aucune donnée de compte n'est donc collectée à ce jour. Si le registre ouvre un jour, la présente politique sera mise à jour avant la collecte (compte, adresse e-mail, journaux techniques, signalements d'abus) et précisera les finalités, durées et sous-traitants concernés.</p>
<h3>Newsletter et événements</h3>
<p>Aucune lettre d'information n'est actuellement diffusée et aucun formulaire d'inscription n'existe. Aucun événement en présentiel n'est organisé par le projet à ce jour.</p>
"""),
        S("finalites", "2. Finalités et bases légales", """
<p>Lorsque des données sont traitées, les finalités et bases légales envisagées sont les suivantes :</p>
""".replace("envisagées", "envisagées") + table(["Traitement", "Donnée", "Finalité", "Base légale"], [
            ["Livraison et sécurité du site", "Journaux techniques (hébergeurs Vercel et GitHub)", "Disponibilité, sécurité, prévention des abus", "Intérêt légitime de l'hébergeur et du responsable de traitement"],
            ["Préférences locales", "Code du Playground, système choisi, préférences", "Confort d'utilisation sur votre appareil", "Consentement (panneau de préférences) ; aucune donnée transmise"],
            ["Compteur d'étoiles GitHub", "Requête API publique", "Afficher le nombre d'étoiles du dépôt", "Intérêt légitime ; requête directe à GitHub, sans stockage côté Frython"],
            ["Futur registre de packages", "Compte, e-mail, journaux — non collectés aujourd'hui", "Publication de paquets, sécurité, prévention des abus", "À définir avant ouverture (contrat, intérêt légitime)"],
        ]) + """
<p>Nous ne réalisons aucun profilage, aucune publicité ciblée et ne vendons ni ne louons aucune donnée personnelle.</p>
"""),
        S("sous-traitants", "3. Sous-traitants et transferts internationaux", """
<p>Les prestataires techniques identifiés à ce jour sont limités à :</p>
""" + table(["Prestataire", "Rôle", "Données concernées", "Garanties"], [
            ["Vercel, Inc. (hébergement principal)", "Diffusion des pages statiques du site", "Journaux techniques, adresse IP, agent utilisateur", "Vercel Privacy Policy et Data Processing Addendum ; transferts vers les États-Unis encadrés par les clauses contractuelles types lorsqu'elles s'appliquent"],
            ["GitHub, Inc. (GitHub Pages, miroir, et GitHub Releases)", "Hébergement miroir des pages statiques, des sources et des binaires ; API publique des étoiles", "Journaux techniques, adresse IP, agent utilisateur", "GitHub General Privacy Statement et Data Protection Agreement ; transferts encadrés par les clauses contractuelles types de la Commission européenne"],
            ["Aucun CDN, outil d'analyse, régie publicitaire ou service d'e-mailing", "—", "—", "—"],
        ]) + """
<p>Vercel, Inc. et GitHub, Inc. sont établis aux États-Unis. L'accès au site depuis l'Union européenne implique donc un transfert de données techniques vers les États-Unis, encadré par les engagements contractuels de Vercel et de GitHub (dont les clauses contractuelles types lorsqu'elles s'appliquent). Pour la Loi 25 (Québec) et le CCPA (Californie), Vercel et GitHub agissent comme fournisseurs de services d'hébergement ; nous ne vendons aucune donnée au sens du CCPA.</p>
"""),
        S("conservation", "4. Durées de conservation", """
<p>Frython ne conserve aucune donnée sur ses propres serveurs (il n'en exploite aucun). Les durées applicables sont :</p>
""" + table(["Donnée", "Emplacement", "Durée"], [
            ["<code>frython_prefs</code>", "localStorage de votre navigateur", "Jusqu'à suppression via le panneau de préférences, effacement des données du navigateur ou effacement manuel — aucun envoi serveur"],
            ["<code>frython_os</code>", "localStorage de votre navigateur", "Jusqu'à suppression (même procédure) — uniquement si les préférences locales sont activées"],
            ["<code>frython_playground_code</code>", "localStorage de votre navigateur", "Jusqu'à suppression (même procédure) — uniquement si les préférences locales sont activées"],
            ["<code>frython_stars</code>", "sessionStorage de votre navigateur", "Fin de l'onglet ou de la session de navigation"],
            ["Fragment d'URL <code>#code=…</code>", "Barre d'adresse et historique de votre navigateur", "Aussi longtemps que vous conservez le lien ou l'historique"],
            ["Journaux techniques Vercel et GitHub Pages", "Infrastructure de Vercel, Inc. et de GitHub, Inc.", "Selon les politiques de conservation de Vercel et de GitHub, hors du contrôle de Frython"],
        ]) + """
<p>Le code exécuté dans le Playground n'est pas conservé sur un serveur : il n'existe donc aucun délai de rétention serveur pour le Playground.</p>
"""),
        S("droits", "5. Vos droits", """
<p>Conformément au Règlement général sur la protection des données (RGPD, UE 2016/679), à la Loi 25 (Québec) et au California Consumer Privacy Act (CCPA), vous disposez selon votre situation de droits d'accès, de rectification, d'effacement (droit à l'oubli), de limitation, d'opposition, de portabilité et de retrait du consentement. Vous pouvez également introduire une réclamation auprès de votre autorité de contrôle (en France, la <a href="https://www.cnil.fr" target="_blank" rel="noopener">CNIL</a> ; au Québec, la Commission d'accès à l'information).</p>
<p>Comme nous ne détenons aucune base de données de comptes, l'essentiel de vos droits s'exerce directement dans votre navigateur : le bouton « Effacer mes données locales » du <a href="#" data-prefs-open>panneau de préférences</a> supprime les clés <code>frython_prefs</code>, <code>frython_os</code> et <code>frython_playground_code</code> ; l'effacement des données du site dans votre navigateur supprime tout le reste. Pour toute question ou demande relative à des journaux détenus par GitHub, contactez-nous via les <a href="{ISSUES}" target="_blank" rel="noopener">issues GitHub</a> ou adressez votre demande directement à GitHub.</p>
<p><strong>Responsable de la protection des données :</strong> Arthur Godart, mainteneur du projet Frython. Aucun délégué à la protection des données (DPO) n'a été désigné, le traitement n'en remplissant pas les conditions légales. Aucune adresse e-mail dédiée n'étant ouverte, les demandes peuvent être formulées via GitHub en évitant les données sensibles, ou directement via les outils de votre navigateur pour les données locales.</p>
""".replace("{ISSUES}", ISSUES)),
        S("securite", "6. Sécurité des données", """
<ul>
  <li><strong>Chiffrement en transit :</strong> le site est servi exclusivement en HTTPS par Vercel et GitHub Pages (TLS). Les téléchargements pointent vers GitHub Releases en HTTPS.</li>
  <li><strong>Minimalité :</strong> aucun serveur applicatif, aucune base de données, aucun compte utilisateur, aucun mot de passe et aucun cookie ne sont gérés par Frython sur ce site.</li>
  <li><strong>Playground :</strong> le code s'exécute dans le bac à sable du navigateur (interpréteur JavaScript), sans accès au système de fichiers ni au réseau depuis le code interprété. Aucun code n'est transmis à un serveur.</li>
  <li><strong>Intégrité des binaires :</strong> les fichiers publiés sont accompagnés d'empreintes SHA-256 dans <code>SHA256SUMS.txt</code> et sur la page <a href="../../download/">Téléchargements</a>.</li>
  <li><strong>Signalement :</strong> pour une faille de sécurité, consultez la <a href="../../security/">politique de sécurité</a>. Aucune donnée de carte bancaire n'est jamais Demandée ni traitée.</li>
</ul>
""".replace("Demandée", "demandée")),
        S("modifications", "7. Modifications de cette politique", """
<p>Cette politique peut être mise à jour pour refléter l'évolution du site (par exemple l'ouverture d'un registre de packages ou d'une newsletter). La date de dernière mise à jour figure en tête de page. En cas de changement important affectant des données personnelles, une information claire sera publiée sur cette page avant l'entrée en vigueur du traitement concerné. Version 1.0 — 20 décembre 2026.</p>
"""),
    ],
))

# ---------------------------------------------------------------------------
# L3 — Cookies
# ---------------------------------------------------------------------------
PAGES.append(L(
    "legal/cookies/",
    "Politique de cookies & traceurs",
    "Politique de cookies de Frython : aucun cookie publicitaire, tableau exhaustif des clés localStorage et sessionStorage, préférences modifiables à tout moment.",
    """<h2>Résumé en langage simple</h2>
<p>Le site Frython ne dépose <strong>aucun cookie</strong>, ni publicitaire, ni analytique, ni social. Il utilise uniquement le stockage local de votre navigateur pour mémoriser quelques préférences pratiques (code du Playground, système d'exploitation choisi). Vous pouvez désactiver ou effacer ces préférences à tout moment avec le bouton ci-dessous.</p>""",
    [
        S("approche", "1. Notre approche « privacy-first »", """
<p>Frython n'utilise aucun cookie publicitaire tiers, aucun pixel de suivi, aucun bouton de réseau social ni outil de mesure d'audience (pas de Google Analytics, Plausible, Matomo ou équivalent). Aucune bannière de consentement intrusive n'est donc nécessaire : rien n'est déposé sans votre action ou sans nécessité fonctionnelle, et le site reste entièrement utilisable si vous refusez les préférences locales.</p>
<p>Les éléments de stockage décrits ci-dessous sont des technologies navigateur (<code>localStorage</code>, <code>sessionStorage</code>) et non des cookies HTTP : ils ne sont pas envoyés au serveur lors des requêtes. Leur finalité est le confort d'utilisation sur votre appareil. L'hébergement Vercel et GitHub Pages peut, de son côté, traiter des journaux techniques serveur, comme expliqué dans la <a href="../privacy/">politique de confidentialité</a> ; cela ne relève pas d'un cookie déposé par ce site.</p>
"""),
        S("tableau", "2. Tableau exhaustif des stockages", """
<p>Le tableau ci-dessous recense l'intégralité des clés utilisées par le site à la date du 20 décembre 2026. Aucune autre clé n'est écrite par les scripts du site.</p>
""" + table(["Nom de la clé", "Technologie", "Catégorie", "Durée de vie", "Finalité"], [
            ["<code>frython_prefs</code>", "localStorage", "Préférence utilisateur", "Jusqu'à effacement (panneau de préférences ou navigateur)", "Enregistre le choix « préférences locales » (activées ou désactivées) afin de respecter votre décision. La mesure d'audience n'est pas active."],
            ["<code>frython_os</code>", "localStorage", "Préférence utilisateur", "Jusqu'à effacement — uniquement si les préférences locales sont activées", "Mémorise le système choisi (Windows, macOS, Linux) dans le sélecteur de la page Téléchargements."],
            ["<code>frython_playground_code</code>", "localStorage", "Fonctionnel / préférence", "Jusqu'à effacement — uniquement si les préférences locales sont activées", "Conserve le dernier code saisi dans le Playground pour le retrouver à votre retour. Ne quitte jamais votre navigateur."],
            ["<code>frython_stars</code>", "sessionStorage", "Fonctionnel", "Durée de l'onglet / de la session", "Met en cache le nombre d'étoiles GitHub affiché dans la barre de navigation pour éviter une requête répétée."],
            ["<code>#code=…</code>", "Fragment d'URL (historique du navigateur)", "Fonctionnel", "Jusqu'à fermeture du lien ou effacement de l'historique", "Encode le code du Playground lorsque vous cliquez sur « Partager ». Ce fragment n'est pas transmis au serveur ; il n'est présent que si vous générez ou ouvrez un lien partagé."],
        ]) + """
<h3>Cookies HTTP</h3>
""" + table(["Cookie", "Émetteur", "Finalité", "Durée"], [
            ["Aucun", "—", "Le site Frython ne dépose aucun cookie HTTP (technique, analytique, publicitaire ou de réseau social).", "—"],
        ]) + """
<p><strong>Services tiers.</strong> Lorsque vous cliquez sur un lien GitHub ou que la barre de navigation interroge l'API publique de GitHub pour le compteur d'étoiles, votre navigateur contacte <code>github.com</code> / <code>api.github.com</code>, qui applique sa propre politique de cookies et de confidentialité. Aucun contenu GitHub n'est intégré sous forme d'iframe ou de script sur ce site.</p>
"""),
        S("gestion", "3. Gérer votre consentement", f"""
<p>Les préférences locales sont activées par défaut pour votre confort, mais vous pouvez les désactiver ou effacer toutes les données stockées à tout moment. Refuser les préférences locales n'empêche pas la consultation du site ; le Playground continuera de fonctionner sans mémorisation de votre code et votre choix de système ne sera pas enregistré.</p>
<p><a class="btn btn-primary" href="#" data-prefs-open>{icon("shield", 16)}<span>Ouvrir le panneau de préférences cookies</span></a></p>
<p>Vous pouvez aussi supprimer les données stockées via les réglages de votre navigateur (outils de développement → Application → Stockage local, ou « Effacer les données de navigation »). La révocation de votre consentement est immédiate et sans conséquence sur votre accès au site.</p>
{callout("info", "<p>Si vous désactivez les préférences locales, le site supprime immédiatement les clés <code>frython_os</code> et <code>frython_playground_code</code> et cesse de les écrire. Seule la clé <code>frython_prefs</code> conserve votre choix (refus) jusqu'à ce que vous l'effaciez vous-même ou changiez d'avis.</p>")}
"""),
        S("duree", "4. Mise à jour et contact", """
<p>Cette politique est susceptible d'évoluer si de nouvelles fonctionnalités sont ajoutées (par exemple une mesure d'audience respectueuse ou un compte développeur pour le registre). Toute nouvelle clé ou tout nouveau traceur serait ajouté à ce tableau et soumis à votre consentement lorsque la réglementation l'exige. Dernière mise à jour : 20 décembre 2026 — version 1.0. Pour toute question : <a href="{ISSUES}" target="_blank" rel="noopener">issues GitHub</a> ou <a href="../privacy/">politique de confidentialité</a>.</p>
""".replace("{ISSUES}", ISSUES)),
    ],
))

# ---------------------------------------------------------------------------
# L4 — Conditions d'utilisation
# ---------------------------------------------------------------------------
PAGES.append(L(
    "legal/terms/",
    "Conditions générales d'utilisation",
    "Conditions générales d'utilisation du site Frython : site, documentation, Playground, registre de packages à venir, responsabilité et droit applicable.",
    None,
    [
        S("acceptation", "1. Acceptation et champ d'application", """
<p>Les présentes conditions générales d'utilisation (« CGU ») encadrent l'accès et l'utilisation du site officiel Frython (pages vitrine, documentation, blog, Playground, pages téléchargement, catalogue de modules et, le cas échéant, futur registre de packages). En consultant le site, vous acceptez ces conditions. Si vous n'acceptez pas tout ou partie des CGU, vous devez cesser d'utiliser le site.</p>
<p>Le code source du langage est distribué sous <a href="../license/">licence MIT</a>, qui régit votre utilisation du compilateur et de la bibliothèque standard. Les présentes CGU régissent l'utilisation du site et de ses services en ligne ; elles ne remplacent pas la licence MIT pour le code.</p>
"""),
        S("playground", "2. Utilisation acceptable du Playground", f"""
<p>Le Playground est une démonstration gratuite qui exécute un sous-ensemble du langage dans votre navigateur au moyen d'un interpréteur JavaScript. Votre code n'est pas envoyé à un serveur Frython. Vous vous engagez néanmoins à ne pas utiliser le Playground pour :</p>
<ul>
  <li>exécuter ou diffuser du code malveillant (rançongiciel, logiciel espion, tentative de déni de service) ;</li>
  <li>tenter de détourner l'interpréteur pour attaquer votre navigateur, votre machine ou des tiers ;</li>
  <li>saturer volontairement les ressources de votre navigateur ou contourner les limites d'exécution destinées à prévenir les boucles infinies ;</li>
  <li>miner des cryptomonnaies, lancer des attaques réseau ou toute activité illicite ;</li>
  <li>tenter d'accéder sans autorisation à des systèmes, comptes ou données.</li>
</ul>
{callout("warning", "<p>Les limites du Playground (modules <code>fichiers</code>, <code>image</code>, <code>parallelisme</code> et classes non disponibles, sous-ensemble du langage) sont indiquées dans la <a href=\"../../docs/\">documentation</a>. Le Playground ne remplace pas un environnement d'exécution sécurisé pour du code non fiable.</p>")}
"""),
        S("comptes-registre", "3. Comptes utilisateurs et publication sur le registre", """
<p>À la date de dernière mise à jour, le site ne propose ni compte utilisateur, ni espace développeur, ni publication de packages : le registre communautaire n'est pas ouvert. Les règles suivantes s'appliqueront lorsque cette fonctionnalité sera lancée et seront complétées par des conditions de publication dédiées :</p>
<ul>
  <li>vous êtes responsable du code et des contenus que vous publiez et devez détenir les droits nécessaires pour les diffuser ;</li>
  <li>vous devez respecter les licences des dépendances et mentionner la licence de votre paquet ;</li>
  <li>il est interdit de publier des logiciels malveillants, du code trompeur, du spam ou de se livrer au typosquatting (nomi qui imite un paquet existant ou officiel) ;</li>
  <li>les données de compte nécessaires (identifiant, adresse e-mail, journaux techniques) seront traitées conformément à la <a href="../privacy/">politique de confidentialité</a>.</li>
</ul>
<p>Tant que le registre n'est pas ouvert, aucun paquet tiers n'est hébergé par le site : le catalogue de la page <a href="../../packages/">Packages</a> ne présente que les modules natifs et le paquet officiel <code>statistiques</code> livrés avec Frython.</p>
"""),
        S("sanctions", "4. Suspension et résiliation", """
<p>Nous pouvons, sans préavis et de bonne foi, refuser l'accès au Playground, retirer ou désactiver un contenu manifestement illicite, dangereux ou contraire aux présentes conditions, et suspendre un compte abusif lorsque des comptes existeront. Ces mesures visent à protéger les utilisateurs, l'intégrité du site et les droits de tiers. Lorsqu'une mesure est prise sur un contenu publié, nous nous efforçons d'en informer l'auteur et d'indiquer le motif, sauf obligation légale contraire ou risque de sécurité.</p>
<p>Vous pouvez cesser d'utiliser le site à tout moment. Les dispositions relatives à la propriété intellectuelle, à la limitation de responsabilité et au droit applicable survivent à la fin de votre utilisation.</p>
"""),
        S("responsabilite", "5. Limitation de responsabilité et absence de garantie", f"""
<p>Le site, la documentation et le Playground sont fournis <strong>« en l'état » et « tels que disponibles » (AS IS)</strong>, sans garantie expresse ou implicite de quelque nature que ce soit, y compris la disponibilité, l'exactitude, l'absence d'erreur, l'aptitude à un usage particulier ou l'absence d'interruption. Frython est un projet open source maintenu à titre personnel ; le site peut être modifié, interrompu ou indisponible sans préavis.</p>
<p>Dans les limites permises par la loi applicable, l'éditeur ne pourra être tenu responsable des dommages directs ou indirects, pertes de données, pertes d'exploitation ou préjudices résultant de l'utilisation ou de l'impossibilité d'utiliser le site, le Playground ou les informations publiées. Les résultats de benchmarks sont indicatifs et dépendent du matériel et de la charge. Cette limitation ne s'applique pas en cas de faute intentionnelle ou lourde, ni ne prive un consommateur des garanties légales auxquelles il ne peut renoncer.</p>
""".replace("{ISSUES}", ISSUES)),
        S("droit", "6. Droit applicable et juridiction", """
<p>Les présentes CGU sont soumises au droit français. En cas de litige, les parties cherchent d'abord une solution amiable via les <a href="{ISSUES}" target="_blank" rel="noopener">issues GitHub</a>. À défaut, les tribunaux français sont compétents, sous réserve des règles impératives protégeant les consommateurs (qui peuvent saisir la juridiction de leur lieu de domicile) et des conventions internationales applicables. Le site est accessible depuis l'étranger ; il appartient à chaque utilisateur de vérifier que l'utilisation du site est conforme aux lois de son pays.</p>
""".replace("{ISSUES}", ISSUES)),
        S("modification", "7. Modification des conditions", """
<p>Les présentes CGU peuvent être modifiées pour tenir compte de l'évolution du site et de ses services (ouverture d'un registre, nouvelle fonctionnalité, évolution légale). La version applicable est celle publiée sur cette page, avec sa date de dernière mise à jour. En cas de modification substantielle et si des comptes enregistrés existaient, les utilisateurs en seraient informés par un avis sur le site ou par e-mail avec un préavis raisonnable avant l'entrée en vigueur. Version 1.0 — 20 décembre 2026.</p>
"""),
    ],
))

# ---------------------------------------------------------------------------
# L5 — Licence
# ---------------------------------------------------------------------------
PAGES.append(L(
    "legal/license/",
    "Licence open source & crédits tiers",
    "Licence MIT du langage Frython : texte intégral, résumé pour les équipes juridiques, documentation et attributions des polices et composants tiers.",
    None,
    [
        S("licence-mit", "1. Licence du compilateur et de la bibliothèque standard", f"""
<p>Le compilateur Frython (<code>natif/</code>), sa bibliothèque standard et les scripts du dépôt <a href="{REPO}" target="_blank" rel="noopener">Artleboss2/frython</a> sont publiés sous <strong>licence MIT</strong>. Le texte intégral figure ci-dessous et dans le fichier <code>LICENSE</code> à la racine du dépôt.</p>
{code_block(LICENSE_TEXT, "text", "LICENSE")}
"""),
        S("resume", "2. Résumé lisible pour les développeurs et équipes juridiques", """
<p>Ce résumé est fourni à titre indicatif et ne remplace pas le texte intégral de la licence.</p>
""" + table(["Ce qui est autorisé", "Ce qui est requis", "Ce qui n'est pas garanti"], [
            ["Usage commercial et personnel ; modification ; redistribution ; intégration dans des logiciels propriétaires ou open source ; sous-licence ; vente de copies.", "Inclure la notice de copyright et la permission (le texte MIT) dans toutes les copies ou portions substantielles du logiciel. Conserver les mentions de droits d'auteur.", "Aucune garantie expresse ou implicite ; l'auteur n'est pas responsable des dommages liés à l'utilisation du logiciel."],
        ]) + """
<p>La licence MIT est compatible avec l'adoption en entreprise : elle n'impose pas de publier le code source de vos propres programmes utilisant Frython. Elle s'applique au code du langage ; le nom, le logo et les textes éditoriaux du site relèvent de la <a href="../trademarks/">politique de marque</a> et du droit d'auteur.</p>
"""),
        S("documentation", "3. Documentation et contenus du site", """
<p>Sauf mention contraire, la documentation du langage (<code>documentation.md</code>, <code>README.md</code>, <code>llms.txt</code>, <code>llms-full.txt</code>), les textes de référence du site et les exemples de code du dépôt sont publiés sous la même licence MIT, cohérente avec le projet. Vous pouvez les citer, les traduire, les adapter et les diffuser en conservant la mention de copyright et la licence.</p>
<p>Les pages juridiques, le logo, les favicons, l'image de partage social et la charte graphique du site ne sont pas couverts par la licence MIT en tant qu'œuvres graphiques ou éditoriales : leur réutilisation est décrite dans les <a href="../notice/">mentions légales</a> et la <a href="../trademarks/">politique de marque</a>.</p>
"""),
        S("tiers", "4. Dépendances tierces et attributions", f"""
<p>Frython ne dépend d'aucune bibliothèque tierce à l'exécution pour son compilateur (aucun crate externe) et le site n'utilise aucune bibliothèque JavaScript ou CSS tierce à l'exécution. Les composants tiers suivants sont utilisés ou embarqués :</p>
{table(["Composant", "Utilisation", "Licence", "Auteur / source"], [
    ["Space Grotesk (600, 700)", "Polices auto-hébergées des titres du site", "SIL Open Font License 1.1", "Florian Karsten — <a href=\"https://fonts.google.com/specimen/Space+Grotesk\" target=\"_blank\" rel=\"noopener\">Google Fonts</a>"],
    ["Inter (400, 500, 600)", "Police auto-hébergée du texte du site", "SIL Open Font License 1.1", "Rasmus Andersson — <a href=\"https://fonts.google.com/specimen/Inter\" target=\"_blank\" rel=\"noopener\">Google Fonts</a>"],
    ["JetBrains Mono (400, 500)", "Police auto-hébergée du code et des terminal", "SIL Open Font License 1.1", "JetBrains — <a href=\"https://fonts.google.com/specimen/JetBrains+Mono\" target=\"_blank\" rel=\"noopener\">Google Fonts</a>"],
    ["Rust (bibliothèque standard)", "Compilation du binaire natif", "MIT / Apache-2.0", "The Rust Project Developers — <a href=\"https://www.rust-lang.org\" target=\"_blank\" rel=\"noopener\">rust-lang.org</a>"],
    ["Inno Setup 6", "Création de l'installateur Windows (outil de build, non embarqué comme bibliothèque)", "Inno Setup License", "Jordan Russell — <a href=\"https://jrsoftware.org/isinfo.php\" target=\"_blank\" rel=\"noopener\">jrsoftware.org</a>"],
    ["Vercel", "Hébergement principal du site statique", "Conditions d'utilisation Vercel", "Vercel, Inc."],
    ["GitHub Pages", "Hébergement miroir du site statique", "Conditions de service GitHub", "GitHub, Inc."],
])}
<p>Le détail des attributions est également disponible dans le fichier <a href="../../NOTICE.txt">NOTICE.txt</a> publié avec le site. Les marques de tiers mentionnées appartiennent à leurs propriétaires respectifs. Pour signaler une omission ou un problème d'attribution : <a href="{ISSUES}" target="_blank" rel="noopener">issues GitHub</a>.</p>
""".replace("{ISSUES}", ISSUES)),
    ],
))

# ---------------------------------------------------------------------------
# L6 — Marques
# ---------------------------------------------------------------------------
PAGES.append(L(
    "legal/trademarks/",
    "Politique de marque",
    "Politique de marque Frython : usages autorisés du nom et du logo, usages soumis à autorisation, charte graphique minimale et téléchargement des logos.",
    """<h2>En bref</h2>
<p>Vous pouvez librement parler de Frython, écrire des tutoriels, des articles et des paquets compatibles en utilisant le nom « Frython » de manière descriptive. En revanche, n'utilisez pas le logo ou le nom d'une manière qui suggère une approbation officielle, une certification ou un produit officiel sans autorisation écrite.</p>""",
    [
        S("elements", "1. Éléments protégés", """
<p>Le projet revendique les droits sur le nom <strong>Frython</strong>, le logo officiel (coq et baguette), le mot-symbole associé et les déclinaisons graphiques publiées sur ce site. À ce jour, aucune demande d'enregistrement de marque n'a été déposée ; le nom et le logo sont protégés par le droit d'auteur et le droit des signes distinctifs applicables. Les visuels sont disponibles pour les usages autorisés ci-dessous :</p>
<ul>
  <li><a href="../../assets/img/logo.png">logo complet PNG (fond transparent, 61 × 70)</a> et <a href="../../assets/img/logo@2x.png">version 2×</a> ;</li>
  <li><a href="../../assets/img/logo-mark.png">emblème seul PNG (61 × 56)</a> et <a href="../../assets/img/logo-mark@2x.png">version 2×</a> ;</li>
  <li><a href="../../assets/img/icone-512.png">icône 512 × 512 PNG</a> ;</li>
  <li><a href="../../assets/img/og-image.png">image de partage 1200 × 630 PNG</a>.</li>
</ul>
<p>Les fichiers sources vectoriels (SVG) ne sont pas publiés à ce jour ; les PNG à fond transparent constituent les déclinaisons officielles téléchargeables.</p>
"""),
        S("usages-autorises", "2. Usages autorisés sans demande préalable", """
<ul>
  <li><strong>Parler de Frython</strong> dans des articles, tutoriels, vidéos, cours, présentations, comparatifs et discussions communautaires, en citant le nom et en renvoyant vers le site officiel ou le dépôt.</li>
  <li><strong>Nommer un paquet ou une bibliothèque compatible</strong> de façon descriptive : par exemple « <code>frython-http</code> » (projet tiers, non officiel) ou « X pour Frython ». Le nom ne doit pas laisser croire qu'il s'agit d'un paquet officiel ; ajoutez une mention claire comme « projet communautaire non affilié ».</li>
  <li><strong>Utiliser le nom dans un contexte éditorial</strong> : titre d'article, nom de meetup ou de groupe d'étude local, à condition d'indiquer clairement qu'il s'agit d'un événement indépendant.</li>
  <li><strong>Afficher le logo tel quel</strong> pour illustrer un article ou renvoyer vers le site, sans le modifier ni le recolorer, et sans suggérer un partenariat inexistant.</li>
</ul>
"""),
        S("autorisation", "3. Usages soumis à autorisation écrite", """
<p>Les usages suivants nécessitent une autorisation écrite préalable du mainteneur (demande via les <a href="{ISSUES}" target="_blank" rel="noopener">issues GitHub</a> avec l'objet « Marque ») :</p>
<ul>
  <li>la création d'une certification, d'un label « officiel », d'un examen ou d'un programme de formation présenté comme approuvé par Frython ;</li>
  <li>l'utilisation du logo sur des produits dérivés commerciaux (vêtements, goodies, logiciels payants, livres) ;</li>
  <li>l'utilisation de « Frython » dans un nom de domaine, un nom d'entreprise, un nom de produit ou un identifiant de réseau social susceptible de prêter à confusion avec le projet officiel ;</li>
  <li>toute utilisation du logo comme icône d'application tierce ou favicon d'un site non officiel ;</li>
  <li>la modification du logo (recoloriage, redessin, ajout d'éléments, déformation) ou l'utilisation de l'emblème dans un autre logo.</li>
</ul>
<p>Le silence ne vaut pas autorisation. Une autorisation accordée pour un usage précis ne s'étend pas aux autres usages et peut être retirée en cas d'usage contraire à l'image du projet.</p>
""".replace("{ISSUES}", ISSUES)),
        S("charte", "4. Charte graphique minimale", """
<ul>
  <li><strong>Ne pas modifier les couleurs</strong> du logo de manière trompeuse (par exemple pour imiter un autre produit) ; les couleurs officielles du coq, de la baguette et du lettrage sont celles des fichiers publiés.</li>
  <li><strong>Ne pas déformer</strong> les proportions ni étirer le logo ; redimensionnez-le proportionnellement.</li>
  <li><strong>Préserver une marge de respiration</strong> autour du logo (au moins la hauteur du coq) et utilisez les PNG à fond transparent sur un fond sombre ou neutre assurant un contraste suffisant.</li>
  <li><strong>Ne pas suggérer une approbation officielle inexistante</strong> : pas de mention « officiel », « certifié », « partenaire » sans autorisation écrite.</li>
  <li><strong>Ne pas utiliser le logo pour un projet politique, haineux ou discriminatoire</strong>, ni dans un contexte illégal.</li>
</ul>
<p>Les couleurs de la charte du site (« Bleu Nuit &amp; Champagne ») sont descriptives et libres d'inspiration ; elles ne constituent pas une marque.</p>
"""),
        S("signalement", "5. Signalement et contact", """
<p>Si vous constatez un usage du nom ou du logo susceptible de créer une confusion, signalez-le via les <a href="{ISSUES}" target="_blank" rel="noopener">issues GitHub</a> ou la procédure <a href="../dmca/">DMCA</a> pour les contenus hébergés sur GitHub. Cette politique pourra évoluer si une marque est enregistrée ou si une fondation reprend la gestion du projet. Dernière mise à jour : 20 décembre 2026.</p>
""".replace("{ISSUES}", ISSUES)),
    ],
))

# ---------------------------------------------------------------------------
# L7 — Sécurité
# ---------------------------------------------------------------------------
PAGES.append(L(
    "security/",
    "Politique de sécurité & divulgation responsable",
    "Politique de sécurité Frython : signalement d'une vulnérabilité, délais d'engagement, périmètre couvert, versions maintenues et remerciements.",
    """<h2>En bref</h2>
<p>Vous avez trouvé une faille ? Merci de ne pas publier d'exploit avant qu'elle soit corrigée. Contactez le mainteneur via GitHub en demandant un canal privé (ou utilisez le formulaire de signalement d'abus GitHub) et fournissez les étapes de reproduction. Aucune adresse e-mail dédiée ni clé PGP n'est publiée à ce jour ; ne transmettez donc pas de secret dans une issue publique.</p>""",
    [
        S("signalement", "1. Signaler une vulnérabilité", f"""
<p>Frython est maintenu à titre personnel. À ce jour, le dépôt GitHub n'a ni adresse <code>security@frython.dev</code> active, ni clé PGP publiée, ni formulaire privé de signalement de vulnérabilités (GitHub Private Vulnerability Reporting désactivé). Les signalements responsables se font donc ainsi :</p>
<ol>
  <li>Ouvrez une <a href="{ISSUES}" target="_blank" rel="noopener">issue GitHub</a> minimale indiquant que vous souhaitez signaler une faille de sécurité et demandez un canal privé, <strong>sans détailler l'exploit</strong>.</li>
  <li>Le mainteneur (<a href="https://github.com/Artleboss2" target="_blank" rel="noopener">@Artleboss2</a>) vous propose ensuite un moyen d'échanger en privé. En parallèle, GitHub permet de signaler un abus via <a href="https://support.github.com/contact/report-abuse" target="_blank" rel="noopener">support.github.com/contact/report-abuse</a>.</li>
</ol>
{callout("warning", "<p><strong>Pas de chiffrement PGP disponible.</strong> Aucune clé publique PGP n'est publiée à ce jour. N'incluez jamais de données sensibles, de jetons d'accès ou d'informations personnelles dans une issue publique. Dès qu'une clé ou un canal privé sera en place, cette page sera mise à jour.</p>")}
<p>Merci d'inclure dans votre rapport : la version concernée (<code>frython --version</code>), le système d'exploitation, une description du problème, des étapes de reproduction minimales, l'impact estimé et, si possible, une suggestion de correctif.</p>
"""),
        S("delais", "2. Délais d'engagement", """
<p>Les délais ci-dessous sont des objectifs de bonne foi (« best effort ») pour un projet open source maintenu à titre personnel :</p>
""" + table(["Étape", "Objectif"], [
            ["Accusé de réception", "Sous 48 heures ouvrées après réception d'un signalement complet"],
            ["Évaluation initiale et gravité", "Sous 5 jours ouvrés"],
            ["Correctif ou plan de correction", "Selon la gravité ; communication régulière avec le rapporteur"],
            ["Divulgation coordonnée", "Publication conjointe après disponibilité du correctif, généralement sous 90 jours ; un délai plus court peut être convenu en cas d'exploitation active"],
        ]) + """
<p>Si le délai ne peut pas être tenu, le rapporteur en est informé avec une estimation mise à jour. Nous ne pratiquons pas de programme de primes (bug bounty) à ce jour et ne pouvons garantir aucune rémunération.</p>
"""),
        S("perimetre", "3. Périmètre couvert", """
<p>Sont dans le périmètre de cette politique :</p>
<ul>
  <li>le compilateur, le lexeur, le parseur, la machine virtuelle, le palier entier et le REPL (<code>natif/</code>) ;</li>
  <li>la bibliothèque standard et les modules natifs Rust (<code>regex</code>, <code>empreintes</code>, <code>fichiers</code>, <code>image</code>, <code>parallelisme</code>, modules historiques) ;</li>
  <li>le chargeur de paquets et la commande <code>--retirer-paquet</code> ;</li>
  <li>le site statique, le Playground JavaScript et les scripts de génération du site ;</li>
  <li>le futur registre de packages et l'installateur Windows (Inno Setup) lorsqu'ils sont concernés.</li>
</ul>
<p><strong>Hors périmètre</strong> : vulnérabilités des hébergeurs Vercel ou GitHub, ou de l'API GitHub (à signaler à l'éditeur concerné), de la chaîne d'outils Rust ou de Windows, ingénierie sociale, déni de service par surcharge de ressources sur le Playground local, et rapports générés automatiquement sans impact démontré.</p>
"""),
        S("versions", "4. Versions maintenues", """
<p>Seule la dernière version stable de la branche 2.2 reçoit des correctifs de sécurité. Les branches antérieures ne sont plus maintenues à ce jour.</p>
""" + table(["Branche", "Dernière version", "Correctifs de sécurité", "Statut"], [
            ["2.2.x", "<code>2.2.1</code> (20 décembre 2026)", "Oui", "Maintenue — version recommandée"],
            ["2.1.x", "<code>2.1.1</code> (19 décembre 2026)", "Non", "Plus maintenue — mettre à jour vers 2.2.1"],
            ["2.0.x", "<code>2.0.0</code> (19 décembre 2026)", "Non", "Plus maintenue"],
            ["1.x (paquet Python historique)", "—", "Non", "Legacy, compatibilité uniquement"],
        ]) + """
<p>La version 2.2.1 corrige notamment une désinstallation dangereuse de paquets (refus des chemins, de <code>.</code>, <code>..</code> et des lecteurs), des appels récursifs avec un mauvais nombre d'arguments dans le palier entier et des cas de regex UTF-8. Voir les <a href="https://github.com/Artleboss2/frython/releases/tag/v2.2.1" target="_blank" rel="noopener">notes de version</a>.</p>
"""),
        S("hall-of-fame", "5. Hall of Fame et remerciements", """
<p>Les chercheurs en sécurité ayant signalé une vulnérabilité de manière responsable sont remerciés ici, avec leur accord, après publication du correctif. <strong>Aucun signalement n'a encore été publié à ce jour.</strong> Si vous souhaitez être crédité (nom, pseudonyme ou organisation, et lien éventuel), indiquez-le dans votre échange avec le mainteneur.</p>
<p>La divulgation responsable est appréciée et contribue directement à la fiabilité de Frython pour les entreprises et les établissements d'enseignement. Dernière mise à jour : 20 décembre 2026.</p>
"""),
    ],
    active="security",
    eyebrow="Confiance",
))

# ---------------------------------------------------------------------------
# L8 — Code de conduite
# ---------------------------------------------------------------------------
PAGES.append(L(
    "legal/code-of-conduct/",
    "Code de conduite",
    "Code de conduite de la communauté Frython : engagements, comportements encouragés et inacceptables, modération, procédure de signalement et mesures.",
    None,
    [
        S("engagements", "1. Nos engagements", """
<p>La communauté Frython — dépôt GitHub, issues, pull requests, Discussions GitHub, blog et Playground — se veut accueillante, respectueuse et inclusive. Nous nous engageons à faire de la participation une expérience exempte de harcèlement pour tout le monde, quels que soient l'âge, la corpulence, le handicap visible ou invisible, l'origine ethnique, les caractéristiques sexuelles, l'identité ou l'expression de genre, le niveau d'expérience, l'éducation, le statut socio-économique, la nationalité, l'apparence physique, la religion ou l'orientation sexuelle.</p>
<p>Nous privilégions la clarté, la pédagogie et la bonne foi : Frython veut rendre la programmation accessible aux francophones, débutants compris.</p>
"""),
        S("comportements", "2. Comportements encouragés et inacceptables", """
<h3>Comportements encouragés</h3>
<ul>
  <li>Faire preuve d'empathie, de patience et de courtoisie, en particulier envers les débutants et les personnes qui apprennent le français comme langue de programmation.</li>
  <li>Donner des retours techniques précis, argumentés et constructifs, en critiquant les idées et le code plutôt que les personnes.</li>
  <li>Respecter les différences d'opinion et de niveau, accepter les critiques fondées et reconnaître ses erreurs.</li>
  <li>Créditer le travail des autres, respecter les licences et citer les sources.</li>
  <li>Signaler les problèmes de sécurité de manière responsable (voir la <a href="../../security/">politique de sécurité</a>).</li>
</ul>
<h3>Comportements inacceptables</h3>
<ul>
  <li>Harcèlement, intimidation, menaces, attaques personnelles, insultes ou propos discriminatoires, en public comme en privé.</li>
  <li>Commentaires à caractère sexuel importun, avances non sollicitées, attention persistante après un refus.</li>
  <li>Publication d'informations privées d'autrui (adresse, e-mail, photo, identité) sans autorisation explicite.</li>
  <li>Spam, autopromotion répétée sans rapport avec le projet, pollution volontaire des discussions, trollage.</li>
  <li>Publication de code malveillant, tentative d'exploitation, contournement des règles de modération ou usurpation d'identité.</li>
  <li>Encouragement ou soutien de l'un des comportements ci-dessus.</li>
</ul>
"""),
        S("moderation", "3. Responsabilités des modérateurs", """
<p>Les modérateurs et la Core Team (à ce jour le mainteneur du projet) sont responsables de clarifier et de faire appliquer ce code de conduite. Ils peuvent supprimer, modifier ou refuser tout commentaire, commit, issue, pull request ou autre contribution contraire à ce code, avec une explication écrite lorsque cela est approprié et sûr.</p>
<p>Ils s'engagent à traiter les signalements de manière confidentielle et impartiale, à ne pas utiliser leur position pour obtenir des avantages personnels et à appliquer les mêmes règles à tous. En cas de conflit d'intérêts (signalement impliquant un modérateur), la personne concernée se retire de la décision.</p>
"""),
        S("signalement", "4. Procédure de signalement confidentiel", """
<p>Pour signaler un comportement inacceptable, contactez le mainteneur en privé via GitHub (<a href="https://github.com/Artleboss2" target="_blank" rel="noopener">@Artleboss2</a>) en indiquant l'objet « Signalement code de conduite », ou utilisez le formulaire officiel de GitHub contre le harcèlement et les abus : <a href="https://support.github.com/contact/report-abuse" target="_blank" rel="noopener">support.github.com/contact/report-abuse</a>.</p>
""".replace("Signalement code", "Signalement code") + """
<p>À ce jour, aucune adresse dédiée (par exemple <code>conduct@frython.dev</code>) n'est active : ne publiez pas de détails sensibles dans une issue publique. Votre signalement doit préciser les faits (dates, liens, captures si possible), les personnes concernées et l'issue souhaitée. Tous les signalements sont examinés dans les meilleurs délais ; vous recevrez une réponse indiquant les suites données dans la mesure compatible avec la confidentialité des autres personnes impliquées.</p>
"""),
        S("mesures", "5. Échelle des mesures", """
<p>Selon la gravité et la répétition des faits, les mesures suivantes peuvent être prises, de la plus légère à la plus lourde :</p>
""" + table(["Niveau", "Mesure"], [
            ["1 — Correction", "Demande privée ou publique de modifier un comportement et rappel du présent code."],
            ["2 — Avertissement", "Avertissement formel, avec conséquences en cas de récidive."],
            ["3 — Exclusion temporaire", "Suspension de la participation (issues, PR, Discussions GitHub) pour une durée déterminée."],
            ["4 — Exclusion définitive", "Interdiction permanente de participer aux espaces gérés par le projet, signalement à GitHub si nécessaire."],
        ]) + """
<p>Les mesures sont proportionnées et motivées. Une personne sanctionnée peut demander un réexamen de la décision par un autre modérateur lorsqu'un tel recours est disponible. Ce code s'applique dans tous les espaces du projet ainsi que dans les espaces publics lorsqu'une personne représente officiellement Frython. Il s'inspire des principes du Contributor Covenant 2.1. Dernière mise à jour : 20 décembre 2026.</p>
"""),
    ],
))

# ---------------------------------------------------------------------------
# L9 — Accessibilité
# ---------------------------------------------------------------------------
PAGES.append(L(
    "legal/accessibility/",
    "Déclaration d'accessibilité",
    "Déclaration d'accessibilité du site Frython : objectif WCAG 2.1 AA, mesures mises en œuvre, limitations connues et canal de retour.",
    None,
    [
        S("objectif", "1. Objectif de conformité", """
<p>Le site officiel Frython vise la conformité au niveau <strong>AA des Web Content Accessibility Guidelines (WCAG) 2.1</strong>. Cette déclaration décrit les mesures mises en œuvre et les limites connues à la date du 20 décembre 2026. Le site n'a pas encore fait l'objet d'un audit d'accessibilité externe (type RGAA) : les éléments ci-dessous reflètent les vérifications internes réalisées lors de sa conception.</p>
"""),
        S("mesures", "2. Mesures mises en œuvre", """
<ul>
  <li><strong>Contrastes</strong> — la palette « Bleu Nuit &amp; Champagne » a été choisie pour offrir un contraste élevé : texte principal <code>#F3F4F6</code>, texte secondaire <code>#CBD5E1</code> et accents champagne <code>#D4BE8A</code> sur les fonds sombres <code>#101622</code>, <code>#161E2E</code> et <code>#0D121C</code>. Les textes informatifs évitent les combinaisons trop pâles ; les éléments décoratifs sont masqués aux technologies d'assistance.</li>
  <li><strong>Navigation au clavier</strong> — un lien d'évitement « Aller au contenu principal » est proposé en début de page ; tous les liens, boutons, onglets, menus et formulaires sont atteignables au clavier ; un style de focus visible (contour champagne) est appliqué ; les onglets partagés prennent en charge les flèches gauche/droite, Début et Fin ; la modale de recherche et le panneau de préférences se ferment avec Échap.</li>
  <li><strong>Structure sémantique et lecteurs d'écran</strong> — titres hiérarchisés, régions <code>header</code>, <code>nav</code>, <code>main</code>, <code>footer</code>, <code>article</code>, attributs ARIA sur les onglets (<code>role="tablist"</code>, <code>aria-selected</code>), les modales (<code>aria-modal</code>, <code>aria-labelledby</code>), les filtres et les boutons de copie. Les icônes purement décoratives portent <code>aria-hidden="true"</code>.</li>
  <li><strong>Mouvement</strong> — les animations (frappe du code, révélation au défilement, lueur de curseur, boutons magnétiques, barres de benchmarks, grille respirante, onglets glissants) sont désactivées ou raccourcies lorsque <code>prefers-reduced-motion: reduce</code> est actif. Le contenu reste intégralement accessible sans animation.</li>
  <li><strong>Typographie et lisibilité</strong> — polices auto-hébergées (aucun appel tiers), corps de texte en Inter, largeur de lecture limitée à 68 caractères, espacement des lignes de 1,65, zoom autorisé (pas de <code>user-scalable=no</code>).</li>
  <li><strong>Responsive et zoom</strong> — mise en page fluide jusqu'aux petits écrans et utilisable à 200 % de zoom sans perte de contenu ; les tableaux larges défilent horizontalement dans un conteneur dédié.</li>
  <li><strong>Formulaires et retours</strong> — étiquettes associées, messages d'état en <code>aria-live</code> (toast de copie, résultats de recherche, exécution du Playground).</li>
</ul>
"""),
        S("limitations", "3. Limitations connues", """
<ul>
  <li><strong>Playground</strong> — l'éditeur est une zone de texte native (<code>textarea</code>) : la coloration syntaxique, les numéros de lignes et le surlignage des erreurs ne sont pas restitués vocalement. Une personne utilisant un lecteur d'écran peut saisir et exécuter du code, mais sans retour vocal sur les numéros de ligne ; le message d'erreur indique le numéro de ligne concerné.</li>
  <li><strong>Recherche globale</strong> — la navigation dans les résultats se fait avec les flèches haut/bas et Entrée ; le piège de focus dans la modale n'est pas encore entièrement verrouillé (le focus peut sortir vers l'arrière-plan en tabulant).</li>
  <li><strong>Graphiques de benchmarks</strong> — les barres sont des éléments visuels accompagnés de valeurs textuelles équivalentes ; les données détaillées sont également disponibles dans des tableaux sur la page Documentation.</li>
  <li><strong>Palette sombre unique</strong> — le site propose un thème sombre par défaut et unique ; un thème clair à contraste renforcé n'est pas disponible à ce jour.</li>
  <li><strong>Documents tiers</strong> — les contenus hébergés sur GitHub (issues, discussions, releases) dépendent de l'accessibilité de la plateforme GitHub.</li>
</ul>
"""),
        S("retour", "4. Retour et amélioration continue", f"""
<p>Si vous rencontrez un obstacle d'accessibilité sur ce site (lecture, navigation clavier, contraste, lecteur d'écran, mouvement), signalez-le via les <a href="{ISSUES}" target="_blank" rel="noopener">issues GitHub</a> avec l'objet « Accessibilité » et, si possible : la page concernée, votre navigateur ou technologie d'assistance, et une description du blocage. Nous nous engageons à accuser réception et à corriger en priorité les obstacles bloquants.</p>
<p>Les améliorations prévues comprennent le renforcement du piège de focus dans les modales, l'annonce vocale des résultats de recherche et du statut d'exécution du Playground, ainsi qu'un audit externe lorsque les ressources du projet le permettront. Dernière mise à jour : 20 décembre 2026.</p>
""".replace("{ISSUES}", ISSUES)),
    ],
))

# ---------------------------------------------------------------------------
# L10 — DMCA
# ---------------------------------------------------------------------------
PAGES.append(L(
    "legal/dmca/",
    "Politique de retrait pour droit d'auteur (DMCA)",
    "Procédure de signalement pour violation de droit d'auteur (DMCA) sur le site et le futur registre de packages Frython : notification, contre-notification et récidive.",
    None,
    [
        S("procedure", "1. Procédure de signalement", f"""
<p>Frython respecte les droits de propriété intellectuelle des tiers. À ce jour, aucun registre communautaire de packages ni forum séparé n'est ouvert : les seuls contenus téléversés par des tiers sont hébergés sur GitHub (dépôt, issues, discussions, releases). Les demandes concernant ces contenus doivent être adressées à GitHub, Inc. via son formulaire officiel : <a href="https://support.github.com/contact/dmca" target="_blank" rel="noopener">support.github.com/contact/dmca</a>.</p>
<p>Pour un contenu hébergé directement sur le site Frython (pages, textes, visuels), ou dès l'ouverture d'un registre de packages, envoyez une notification de retrait au mainteneur via les <a href="{ISSUES}" target="_blank" rel="noopener">issues GitHub</a> en demandant un canal privé, ou par courrier à l'attention de l'hébergeur GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, États-Unis, conformément au Digital Millennium Copyright Act (17 U.S.C. § 512). Aucun agent DMCA n'est enregistré auprès du U.S. Copyright Office à ce jour.</p>
<p>Nous traitons les notifications complètes dans un délai raisonnable et retirons ou désactivons l'accès au contenu prétendument contrefaisant en attendant l'issue de la procédure.</p>
""".replace("{ISSUES}", ISSUES)),
        S("notification", "2. Éléments obligatoires d'une notification", """
<p>Pour être valable, une notification de violation de droit d'auteur doit inclure :</p>
<ol>
  <li>la signature physique ou électronique de la personne autorisée à agir pour le titulaire du droit d'auteur ;</li>
  <li>l'identification de l'œuvre protégée ou des œuvres concernées (titre, description, numéro d'enregistrement le cas échéant) ;</li>
  <li>l'identification précise du contenu prétendument contrefaisant et de son emplacement (URL complète sur le site, le dépôt ou le registre) permettant de le localiser ;</li>
  <li>vos coordonnées (nom, adresse, téléphone, adresse e-mail) pour permettre à l'éditeur ou au contrevenant de vous contacter ;</li>
  <li>une déclaration de bonne foi indiquant que vous estimez que l'utilisation du contenu n'est pas autorisée par le titulaire du droit, son agent ou la loi ;</li>
  <li>une déclaration, sous peine de parjure, que les informations de la notification sont exactes et que vous êtes titulaire du droit ou autorisé à agir en son nom.</li>
</ol>
"""),
        S("contre-notification", "3. Procédure de contre-notification", """
<p>Si votre contenu a été retiré ou désactivé et que vous estimez que le retrait résulte d'une erreur ou d'une identification erronée, vous pouvez adresser une contre-notification à l'éditeur ou à l'agent désigné (via le même canal que la notification initiale). Elle doit comporter :</p>
<ol>
  <li>votre signature physique ou électronique ;</li>
  <li>l'identification du contenu retiré et l'URL ou l'emplacement où il apparaissait avant le retrait ;</li>
  <li>une déclaration sous peine de parjure indiquant que vous croyez de bonne foi que le contenu a été retiré ou désactivé par erreur ou mauvaise identification ;</li>
  <li>votre nom, adresse postale et numéro de téléphone ;</li>
  <li>une déclaration indiquant que vous acceptez la compétence du tribunal fédéral du district où vous résidez (ou, si vous résidez hors des États-Unis, d'un district judiciaire fédéral américain) et que vous accepterez la notification de procédure de la part de la personne ayant fourni la notification initiale ou de son représentant.</li>
</ol>
<p>Sauf si le plaignant initial informe l'éditeur qu'il a engagé une action en justice dans les délais prévus par la loi (généralement 10 à 14 jours ouvrés selon la législation applicable), le contenu pourra être rétabli.</p>
"""),
        S("repetition", "4. Récidive et abus", """
<p>Dans le cadre du futur registre de packages et de tout espace communautaire hébergé par Frython, les comptes ou utilisateurs faisant l'objet de notifications de retrait répétées et fondées seront suspendus ou exclus. Toute notification matériellement fausse peut engager la responsabilité de son auteur pour les dommages causés (article 512(f) du DMCA ou dispositions équivalentes).</p>
<p>La présente politique ne constitue pas un avis juridique. En cas de doute sur vos droits, consultez un conseil spécialisé en propriété intellectuelle. Dernière mise à jour : 20 décembre 2026.</p>
"""),
    ],
))
