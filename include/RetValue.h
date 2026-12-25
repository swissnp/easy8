/************************************************************************/
/*COMMON RETURN                                                                     
*/
/************************************************************************/
#define RET_NVD_ISVIEW						1       //The return value of the network video decoder SDK interface, there is an NVS being connected
#define RET_ALREADY_CONNECT					1		// already established link

#define RET_NOTHING						((void)0)
#define RET_SUCCESS							0		//success
#define RET_FAILED							-1		//fail
#define RET_NVD_INVALIDID					-1		//The network video decoder SDK returns the return value, the specified decoder does not exist
#define RET_MALLOC_FALIED					-2		// Failed to apply for memory
#define RET_NVD_UNINIT						-2		//The return value of the SDK interface of the network video decoder, the development kit has not been initialized/initialization failed
#define RET_INVALIDPARA						-3		// pass in illegal parameters
#define RET_FAILED_UPGRADE					-4		//The return value of the SDK interface of the network video server, the upgrade failed
#define RET_NVD_OUTMEMERY					-4		//The return value of the network video decoder SDK interface, the memory allocation error
#define RET_APPLYMEMORY_FAILED				-5		// memory request failed
#define RET_NVDNOACCOUNT					-5		//The return value of the network video decoder SDK interface, the user name is wrong
#define RET_NVDNOPASS						-6		//The return value of the SDK interface of the network video decoder, the password is wrong
#define RET_INVALIDFILE						-7		//The file format is illegal
#define RET_NOTLOGON						-8		//No login, or the login handle is invalid
#define RET_LOGING							-9		// logged in or logging in
#define RET_NVD_MAXDEC						-10		//Maximum number of connections reached
#define	RET_BUFFER_FULL						-11		//The buffer is full, the data is not put into the buffer
#define RET_NVD_UPGRADING					-11		//The return value of the network video decoder SDK upgrade interface is being upgraded
#define RET_FORBID_OPT						-12		// operation not allowed
#define RET_NVD_RELOOPITEM					-13		//Add duplicate connections to the circular list
#define RET_NVD_RECONNECT					-14		// Repeat the connection to NVS
#define RET_INVALIDPOS						-15		// position out of bounds
#define RET_NOCONNECTED						-16		//The connection has not been established yet
#define RET_POS_X_Y							-17		// illegal coordinates
#define	RET_BUFFER_WILL_BE_FULL				-18		// is about to be full, reduce the frequency of sending data
#define RET_NVD_NULL_PTR					-18		//null pointer
#define	RET_BUFFER_WILL_BE_EMPTY			-19		//will be empty, increase the frequency of sending data
#define RET_NVD_UNDEFINED_BEHAVIOR			-19		//The return value of the network video decoder SDK interface, undefined behavior
#define RET_BUFFER_IS_OK					-20		//normally can put data
#define RET_NVD_INVALID_BUFF_SIZE			-20		//The return value of the SDK interface of the network video decoder is invalid buffer size
#define RET_INVALID_ARRAY_INDEX				-21		// invalid array subscript
#define RET_NVD_INVALID_PARAM				-22		// parameter is invalid
#define RET_REPEAT_SET						-23		// repeat settings
#define RET_BUILD_PROTOCOL_FAILED			-24		//build protocol error
#define RET_SEND_PROTOCOL_FAILED			-25		//send protocol error
#define RET_NVD_NO_IDLE_ITEM				-26		//no idle item
#define RET_INVALID_FILEHEADER				-27		//invalid file header
#define RET_LIGHTMODE_NOTSUPPORT			-28		//sdk light mode not support get para
#define RET_LOAD_OSCORE_FAILED				-29		//sdk load OsCore.dll fail
#define RET_INVALID_OPT_TYPE				-30		// illegal operation type
#define RET_NOT_FIND_VALIED_PLAYER_ID		-31		//not find valild playerid
#define RET_STARTPLAY_FAILED				-32		//start play failed
#define RET_INIT_DATACHAN_FAIL				-33		// Failed to initialize data channel
#define RET_START_RECV_FAIL					-34		// Failed to establish connection
#define RET_ERROR_NO_DRAW					-35     //No free Draw
#define RET_UNSUPPORT_STREAM				-36     // unsupported stream
#define RET_NOT_FOUND_VALIED_COMPOSEID		-37		//not find valild composeid
#define RET_UNSUPPORT_APICALL				-38     //Unsupported interface calls
#define RET_RELEASE_QUERY_FAILED			-39		//Failed to release query task resources
#define RET_GET_VIDEOSIZE_FAILED			-40		// Failed to get resolution
#define RET_GET_DEVICETYPE_FAILED			-41		//Failed to get serial device type
#define RET_GET_SENSORFLIP_FAILED			-42		//Failed to get CMOS lens flip
#define RET_HOST_DOMAINNAME_FAILED          -43     // Failed to resolve domain name
#define RET_INIT_NETWORK_FAILED            	-44     // Failed to initialize network
#define RET_CONNECT_NETWORK_FAILED         	-45     // Failed to connect to network
#define RET_SERVICES_REPLY_FAILED          	-46     // Service reply result is failure, corresponding protocol field value is 1
#define RET_SERVICES_REPLY_NOTRESPOND      	-47     // Service reply result is timeout (web did not respond), corresponding protocol field value is 2
#define RET_SERVICES_REPLY_UNKNOWN         	-48     // Service reply result is unknown initial state
#define RET_WAIT_SERVICES_REPLY_TIMEOUT    	-49     // Timeout while waiting for service reply
#define RET_GETDATA_END						-50		//Getting data ends normally, read to the end of the file or play stop position
#define RET_SEARCH_END						-53		//Read the end of the file and no frame is found
#define RET_NVD_ERR_SYSTEM					-100	//system error				
#define RET_INVALID_PARA					-101	// illegal parameter
#define RET_DEVICE_NOT_LOGON				-102	//The device is not logged in
#define RET_MEMORY_OVER						-103	//Not enough storage
#define RET_ERR_AUTHORITY					-104	//Insufficient permissions
#define RET_SEND_LIST_FULL					-105	// Send list is full
#define RET_DEVICE_CAPTURE_FAIL				-106	//The remote capture of the device fails, and the data length returned by the device is 0
#define RET_DEVICE_CAPTURE_TIMEOUT			-107	//The remote capture of the device times out, the device does not reply data
#define RET_INVALID_LOGONID					-108	//The incoming login handle is invalid or illegal
#define RET_CALLCURLAPI_FALIED				-109	// Failed to call curl library interface
#define RET_INVALID_MEMORY					-110	// illegal memory
#define RET_NEW_CLASS_FAILED				-111	// Failed to create new class
#define RET_RECV_LIST_FULL					-112	//The receiving linked list is full, the performance is insufficient, and the data cannot be processed
#define RET_EXCEED_USABLE_PLAYER_NUM 		-113 	//The number of streaming players currently in use exceeds the maximum available number of streaming players
#define RET_MAX_USABLE_PLAYER_NUM_ERR 		-114 	//The maximum number of available streaming players set is incorrect
#define RET_RECV_FILE_MAX_COUNT				-115	//The number of download streams has reached the maximum allowed

#define RET_SYSTEM_CALL_FAILED				-200	// Failed to call system function
#define RET_SDK_CALL_FAILED     			-201	// Failed to call SDK interface
#define RET_INNER_CALL_FAILED				-202	// Failed to call internal function
#define RET_DRAW_CREATE_FAILED				-203	// Failed to create Draw
#define RET_NOSUPPORT_PARATYPE				-204	//Lightweight get parameter types that are not supported by parameters
#define RET_LIGHTLOGON_NETERROR				-205	//Lightweight protocol network error
#define RET_LIGHTLOGON_GET_TIME_OUT			-206	//Lightweight sending protocol waits for the device to reply and times out
#define RET_DEV_NOT_SUPPORT					-207	//The device does not support the current parameter acquisition method
#define RET_GETREGDEVCOUNT_TIMEOUT			-208	//Active mode with directory to get the total number of registered devices timeout
#define RET_ERR_RECREATE_DECODER			-209	//Need to recreate the decoder
#define RET_FACE_CUT_QUERY_TIMEOUT			-210	//Query the face matting result timeout and return
#define RET_GETREGASSIGNPROXY_TIMEOUT		-211	//Timeout to obtain proxy information allocated to the device from the directory server
#define RET_QUERYREGNVSBYID_TIMEOUT			-212	//Timeout to query the registered device information from the directory server according to the factory ID
#define RET_QUERYNVSBYDOMAINNAME_TIMEOUT	-213	//Timeout to query the registered device information from the directory server according to the domain name
#define	RET_INNER_XMLCHAN_EMPTY				-214	//Internal XmlChan is empty
#define RET_INNER_ENCAPXML_FAILED			-215	//Failed to encapsulate xml protocol internally
#define RET_INNER_DEALXML_FAILED			-216	//Failed to parse the xml protocol internally
#define RET_ACTIVE_SENDXML_FAILED			-217	// Failed to send xml request in active mode
#define RET_ACTIVE_RECVXML_TIMEOUT			-218	//Send xml request in active mode and wait for the device to reply timeout
#define RET_REMOTEWAKEUP_TIMEOUT			-219	//Wake up the dormant device according to the device factory ID
#define RET_ACTIVE_QUERYNVSDORMANCY_TIMEOUT	-220	//Query the sleep state of the device according to the device factory ID
#define RET_GDDZ_AUTHENTICATION_FAILED		-221	//GDDZ Bidirectional authentication failure

#define RET_SYNCLOGON_TIMEOUT				-300	//Synchronous login times out, the network is normal, but the peer does not respond
#define RET_SYNCLOGON_USENAME_ERROR			-301	//Synchronous login failed, username does not exist, default username: admin
#define RET_SYNCLOGON_USRPWD_ERROR			-302	//Synchronous login failed, the password is wrong, the default password: 1111, if the user has changed the password, please enter the correct password.
#define	RET_SYNCLOGON_PWDERRTIMES_OVERRUN	-303	//Synchronous login fails, the number of incorrect passwords exceeds the limit, and the account is locked
#define RET_SYNCLOGON_NET_ERROR				-304	//Synchronous login failed, network connection error
#define RET_SYNCLOGON_PORT_ERROR			-305	//Synchronous login failed, the communication port input is incorrect, the default incoming port is 3000
#define RET_SYNCLOGON_UNKNOW_ERROR			-306	//Sync login failed, error unknown
#define RET_SYNCREALPLAY_TIMEOUT			-307	//The synchronous connection video times out, the peer does not send the video header protocol
#define RET_SYNCREALPLAY_FAIL				-308	//Failed to play the video when the video is connected synchronously
#define RET_SYNCSUSPENDVCA_CONFIGING		-309	//Synchronous pause intelligent analysis failed, intelligent analysis parameters are being set by other clients
#define RET_SYNCSUSPENDVCA_FAIL				-310	//Synchronous pause intelligent analysis failed, the device did not return the code
#define RET_SYNCOPENVCA_CONFIGING			-311	// Failed to enable intelligent analysis synchronously, intelligent analysis parameters are being set by other clients
#define RET_SYNCOPENVCA_FAIL				-312	// Failed to enable intelligent analysis synchronously, the device did not return the code
#define RET_SYNCOPTVCA_TIMEOUE				-313	//Synchronization pause/enable Smart analysis timeout
#define RET_SYNCTALK_SOCKET_ERR				-320	//Synchronous intercom sending protocol failed, network error
#define RET_SYNCTALK_INNERCON_ERR			-321	// Failed to enable two-way intercom for synchronous intercom
#define RET_SYNCTALK_BEGIN_ERR				-322	//Synchronous intercom start reply failed
#define RET_SYNCTALK_END_ERR				-323	//Synchronous intercom stop reply failed
#define RET_SYNCTALK_DEV_ERR				-324	//Synchronous intercom device reply failed
#define RET_SYNCTALK_RECSOUND_ERR			-325	// Failed to collect audio data for synchronous intercom
#define RET_SYNCTALK_ALREADY_CONN			-326	//The synchronous intercom has established a connection
#define RET_SYNCCAPTURE_INVALID_MEM			-329	//The synchronous capture interface passes in an illegal memory address. Generally, the pointer variable inside the structure does not apply for memory space.
#define RET_SYNCMSG_TIMEOUT					-330	//The synchronous interface waits for the message timeout return value


#define RET_DEC_NOT_INIT					-401	//The decoder is not initialized
#define RET_DEC_NO_FREE_HANDLE				-402	//The decoder handle is not free and has been used up
#define RET_DEC_ILLEGAL_HANDLE				-403	//The decoder handle is invalid
#define RET_DEC_ILLEGAL_PARAM				-404	//The parameter passed to the decoder is invalid
#define RET_DEC_NOT_CREATE					-405	//decoder not created
#define RET_DEC_CREATE_FAILED				-406	//decoder creation failed
#define RET_DEC_MEMORY_OVER					-407	//The decoder is out of memory
#define RET_DEC_NOT_SHOW_PRE_I				-408	//The decoder does not display the last I frame
#define RET_DEC_HS_LOAD_FAILED				-410	//decoder HS failed to load library
#define RET_DEC_HS_NEED_MORE				-411	//Decoder HS stream decoding, data is not enough
#define RET_DEC_HS_NO_PIC					-412	//Decoder HS decoding failed, no image output
#define RET_DEC_HS_ERR_HANDLE				-413	//Decoder HS handle is empty or output parameter is empty
#define RET_DEC_HS_FAILED					-414	//Decoder HS decoding failed
#define RET_DEC_FF_LOAD_FAILED				-420	//The decoder FF failed to load the library
#define RET_DEC_FF_NOT_FIND_DECODER			-421	//Decoder FF lookup failed
#define RET_DEC_FF_ALLOC_FAILED				-422	//Decoder FF failed to apply for memory
#define RET_DEC_FF_OPEN_FAILED				-423	// Decoder FF failed to open context
#define RET_DEC_FF_VIDEO2_FAILED			-424	//Decoder FF video decoding failed
#define RET_DEC_FF_AUDIO_ILLEGAL_HEAD		-425	//The decoder FF audio header is wrong
#define RET_DEC_FF_AUDIO_LESS				-426	//The decoder FF audio data is not enough
#define RET_DEC_FF_AUDIO4_FAILED			-426	//Decoder FF audio decoding failed
#define RET_DEC_FF_FAILED					-427	//Decoder FF decoding failed
#define RET_DEC_FF_HW_UNSUPPORT				-428	//Types not supported by the decoder FF hard solution
#define RET_DEC_AUDIO_OVER_LEN				-429	//The incoming buff length of the decoder audio decoding is not enough
#define RET_DEC_VIDEO_OVER_LEN				-430	//The incoming buff length of the decoder video decoding is not enough

#define RET_FM_CPC_LIBRARY					-500	//Encryption card driver loading failed
#define RET_FM_CPC_OPENDEVICE				-501	//Encryption card opening failed
#define RET_FM_CPS_SM3INIT					-502	//Encryption card initialization failed
#define RET_FM_CPS_SM3UPDATE				-503	//Encryption card data update failed
#define RET_FM_CPS_SM3FINAL					-504	//Encryption card failed to calculate MAC

#define RET_SHOW_VA_BUSY					-1000	// video shows - va gpu hangs





