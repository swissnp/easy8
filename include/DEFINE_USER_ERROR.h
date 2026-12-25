#ifndef _DEFINE_USER_ERROR_H
#define _DEFINE_USER_ERROR_H

//Detailed error description provided to the user
#define USER_ERROR  0x10000000
#define ERROR_NO_DEV					(USER_ERROR+0x01)   // no device found
#define ERROR_UNLOGON					(USER_ERROR+0x02)   // not logged in
#define ERROR_PARAM_OVER				(USER_ERROR+0x03)   //parameter out of bounds
#define ERROR_REOPERATION				(USER_ERROR+0x04)   // repeat the operation
#define ERROR_WSASTARTUP				(USER_ERROR+0x05)   //WSAStartup failed to execute
#define ERROR_CREATEMSG					(USER_ERROR+0x06)   // Failed to create message loop
#define ERROR_NOSUPPORTRECORD   		(USER_ERROR+0x07)   //Does not support front-end video recording
#define ERROR_INITCHANNELNET    		(USER_ERROR+0x08)   // channel network creation failed
#define ERROR_CREATEDDRAW       		(USER_ERROR+0x09)   //Unable to create more DirectDraw
#define ERROR_NO_CHANNEL				(USER_ERROR+0x0A)   //The channel is not created
#define ERROR_NO_FUN            		(USER_ERROR+0x0B)   //No such function
#define ERROR_PARAM_INVALID     		(USER_ERROR+0x0C)   //Invalid argument
#define ERROR_DEV_FULL					(USER_ERROR+0x0D)   //device list is full
#define ERROR_LOGON						(USER_ERROR+0x0E)	//The device has been logged in and is logging in
#define ERROR_CREATECPUTHREAD   		(USER_ERROR+0x0F)	// Failed to create CPU detection thread
#define ERROR_CREATEPLAYER      		(USER_ERROR+0x10)   // Failed to create Player
#define ERROR_NOAUTHORITY				(USER_ERROR+0x11)   //Insufficient permissions
#define ERROR_NOTALK            		(USER_ERROR+0x12)   // not talking
#define ERROR_NOCALLBACK				(USER_ERROR+0x13)   // no device callback function
#define ERROR_CREATEFILE        		(USER_ERROR+0x14)   // Failed to create file
#define ERROR_NORECORD					(USER_ERROR+0x15)   //Not the recording initiated from the current Player
#define ERROR_NOPLAYER					(USER_ERROR+0x16)   //There is no corresponding Player
#define ERROR_INITCHANNEL       		(USER_ERROR+0x17)   //The channel is not initialized
#define ERROR_NOPLAYING         		(USER_ERROR+0x18)   //Player is not playing
#define ERROR_PARAM_LONG				(USER_ERROR+0x19)   //The length of the string parameter is too long
#define ERROR_INVALID_FILE      		(USER_ERROR+0x1A)   //The file does not meet the requirements
#define ERROR_USER_FULL					(USER_ERROR+0x1B)   //User list is full
#define ERROR_USER_DEL					(USER_ERROR+0x1C)  	//The current user cannot be deleted
#define ERROR_CARD_LOAD					(USER_ERROR+0x1D)	// failed to load card dll
#define ERROR_CARD_CORE					(USER_ERROR+0x1E)	// failed to load the card kernel
#define ERROR_CARD_COREFILE				(USER_ERROR+0x1F)	//Failed to load card kernel file
#define ERROR_CARD_INIT					(USER_ERROR+0x20)	//card initialization failed
#define ERROR_CARD_COREREAD				(USER_ERROR+0x21)	//Failed to read the card kernel file
#define ERROR_CHARACTER_LOAD			(USER_ERROR+0x22)	// failed to load font
#define ERROR_NOCARD					(USER_ERROR+0x23)   //card not initialized
#define ERROR_SHOW_MODE					(USER_ERROR+0x24)   //Display mode is not set
#define ERROR_FUN_LOAD					(USER_ERROR+0x25)	//function not loaded
#define ERROR_CREATE_DOWNLOAD			(USER_ERROR+0x26)	// no more download channels available
#define	ERROR_PROXY_DELACT				(USER_ERROR+0x27)   // delete the active mode server
#define ERROR_PROXY_HASCONNECT			(USER_ERROR+0x28)	// there is also a connection
#define ERROR_PROXY_NOPROXY				(USER_ERROR+0x29)   //The agent is not started
#define ERROR_PROXY_IDENTITY			(USER_ERROR+0x2A)	// not the identity of the proxy
#define	ERROR_CONNECT_MAX				(USER_ERROR+0x2B)	//The connection has reached the maximum
#define	ERROR_NO_DISK					(USER_ERROR+0x2C)	// no storage device attached
#define	ERROR_NO_DRAW					(USER_ERROR+0x2D)	//Not enough Draw
#define	ERROR_INIT_DATA_CHAN			(USER_ERROR+0x2E)	// Failed to initialize data channel
#define	ERROR_SOCKET_CLOSED				(USER_ERROR+0x2F)	//socket close
#define	ERROR_SOCKET_SEND_DATA			(USER_ERROR+0x30)	//socket failed to send data
#define	ERROR_DO_UPGRADING				(USER_ERROR+0x31)	//upgrading
#define ERROR_ALREADY_INTERTALK			(USER_ERROR+0x32)	//A two-way intercom is in progress
#define ERROR_FUNCTION_NOT_SUPPORTED	(USER_ERROR+0x33)	//Function not supported by this device
#define ERROR_DISPLAY_ON_OTHER_WND		(USER_ERROR+0x34)	// being displayed in another window
#define ERROR_BUFFER_TOO_SMALL			(USER_ERROR+0x35)	//buffer too small
#define ERROR_NVR_NOT_SUPPORT			(USER_ERROR+0x36)	//This device does not support NVR related functions
#define	ERROR_SOCKET_NULL				(USER_ERROR+0x37)	//socket not created or released
#define	ERROR_EVENT_NOT_ENABLE			(USER_ERROR+0x38)	//This event is not enabled in this rule
#define ERROR_RULE_NOT_ENALE			(USER_ERROR+0x39)	//This rule is not enabled
#define	ERROR_INIT_CHAN					(USER_ERROR+0x3A)	// Failed to initialize the channel
#define	ERROR_PROLEN_INVALID 			(USER_ERROR+0x3B)	//The protocol length is invalid
#define	ERROR_UNSUPPORT_CHARSET 		(USER_ERROR+0x3C)	//unsupported charset
#define ERROR_CHARTRANS_FAILED			(USER_ERROR+0x3D)	// character transcoding failed
#define ERROR_WAITREPLY_FAILED			(USER_ERROR+0x3E)	//Waiting for the device or directory server to return the code failed (no return code or timeout)
#define ERROR_NOTFOUND_PLAYERID			(USER_ERROR+0x3F)	//No valid playerID found inside the SDK
#define ERROR_UNSUPPORT_STREAM			(USER_ERROR+0x40)	// The stream type is not supported
#define ERROR_INVALID_DECLIBIDX			(USER_ERROR+0x41)	//Decoding library index is invalid
#define ERROR_SYNCSTARTRECV_TIMEOUT		(USER_ERROR+0x42)	//Sync blocking connection video timeout
#define ERROR_USERINPUT_NULLPTR			(USER_ERROR+0x43)	//User passes in a null pointer
#define ERROR_IPANDID_BOTHINVALID		(USER_ERROR+0x44)	//The user's incoming device IP and factory ID are illegal
#define ERROR_INVALID_IPADDR			(USER_ERROR+0x45)	//User passes in invalid ip address
#define ERROR_INVALID_BUFLEN			(USER_ERROR+0x46)	//The user passes in an invalid buffer length
#define ERROR_CUR_UPGRADING 			(USER_ERROR+0x47)	// is upgrading
#define	ERROR_BUILD_PROTOCOL			(USER_ERROR+0x48)	// build protocol error
#define ERROR_INNERCALL_FAILED			(USER_ERROR+0x49)	// Failed to call internal function
#define	ERROR_COMMANDCHAN_EMPTY			(USER_ERROR+0x50)	//CommanChan is empty
#define ERROR_GET_VIDEOSIZE_FAILED		(USER_ERROR+0x51)	// Failed to get resolution
#define ERROR_GET_DEVICETYPE_FAILED		(USER_ERROR+0x52)	//Failed to get serial device type
#define ERROR_GET_SENSORFLIP_FAILED		(USER_ERROR+0x53)	//Failed to get CMOS lens flip
#define ERROR_MALLOCMEM_FALIED			(USER_ERROR+0x54)	// Failed to apply for memory
#define ERROR_CALLCURLAPI_FALIED		(USER_ERROR+0x55)	// Failed to call curl library interface
#define	ERROR_INNER_XMLCHAN_EMPTY		(USER_ERROR+0x56)	//Internal XmlChan is empty
#define ERROR_INNER_ENCAPXML_FAILED		(USER_ERROR+0x57)	//Failed to encapsulate xml protocol internally
#define ERROR_INNER_DEALXML_FAILED		(USER_ERROR+0x58)	//Failed to parse the xml protocol internally
#define ERROR_ACTIVE_SENDXML_FAILED		(USER_ERROR+0x59)	// Failed to send xml request in active mode
#define ERROR_ACTIVE_RECVXML_TIMEOUT	(USER_ERROR+0x60)	//Send xml request in active mode and wait for the device to reply timeout
#define ERROR_START_TCP_SERVER			(USER_ERROR+0x61)	//Failed to create proxy
#define ERROR_LOAD_LIBRARY				(USER_ERROR+0x62)	//Failed to load library

#endif
