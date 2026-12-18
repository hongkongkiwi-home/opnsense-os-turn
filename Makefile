PLUGIN_NAME=		turn
PLUGIN_VERSION=		0.2.0
PLUGIN_COMMENT=		Authenticated STUN/TURN server for WebRTC signalling (coturn or native Rust engine)
PLUGIN_DEPENDS=		turnserver
PLUGIN_MAINTAINER=	andy@starship.nexus
PLUGIN_TIER=		3
PLUGIN_WWW=		https://github.com/hongkongkiwi-selfhosted/opnsense-os-turn
PLUGIN_DEVEL=		yes

.include "../../Mk/plugins.mk"
