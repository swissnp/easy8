# Easy7 CMS SDK 9.4.2 and direct viewing

The official Windows archive matched the published MD5 D5317F9A6A34E1802DDFDBF321834A4E. Both bundled server variants contain matching Java bytecode for the two services below. CFR 0.152 was used offline on those classes. The vendor installer and services were never launched.

- [Login service](reviewsdk/com/tiandy/pangu/framework/server/service/users/impl/AuthUsersService8_3_1_0Impl.java) delegates loginUser to the platform authentication service. No EasyLive cloud login flow was identified.
- [Video service](reviewsdk/com/tiandy/pangu/framework/server/service/video/impl/RTSPVideoStreamServiceImpl8_6_1_0.java) builds RTSP URLs using channel, recorder and middleware information. No peer negotiation or direct-only enforcement was found in that path.

The protocol document covers a CMS platform API. The results do not establish transport behavior inside a separate Easy7 desktop client or the recorder firmware. No credentials, account changes or media were needed.
