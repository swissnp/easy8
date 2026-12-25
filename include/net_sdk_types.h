
#ifndef _NET_SDK_TYPES_H_
#define _NET_SDK_TYPES_H_

#ifndef LEN_2
#define LEN_2   2
#endif

#ifndef LEN_4
#define LEN_4   4
#endif
#ifndef LEN_6
#define LEN_6   6
#endif

#ifndef LEN_8
#define LEN_8   8
#endif


#ifndef LEN_10
#define LEN_10	10
#endif

#ifndef LEN_15
#define LEN_15	15
#endif

#ifndef LEN_16
#define LEN_16  16
#endif

#ifndef LEN_17
#define LEN_17  17
#endif

#ifndef LEN_20
#define LEN_20  20
#endif

#ifndef LEN_24
#define LEN_24  24
#endif

#ifndef LEN_31
#define LEN_31  31
#endif

#ifndef LEN_32
#define LEN_32  32
#endif

#ifndef LEN_33
#define LEN_33  33
#endif

#ifndef LEN_36
#define LEN_36  36
#endif

#ifndef LEN_64
#define LEN_64  64
#endif

#ifndef LEN_65
#define LEN_65		65
#endif

#ifndef LEN_96
#define LEN_96	96
#endif
#ifndef LEN_128
#define LEN_128 128
#endif

#ifndef LEN_250
#define LEN_250	250
#endif

#ifndef LEN_256
#define LEN_256 256
#endif


#ifndef LEN_255
#define LEN_255 255
#endif

#ifndef LEN_300
#define LEN_300 300
#endif

#ifndef LEN_512
#define LEN_512 512
#endif

#ifndef LEN_1024
#define LEN_1024 1024
#endif

#ifndef MAX_TOTAL_CHANNEL_NUM
#define MAX_TOTAL_CHANNEL_NUM	128
#endif
#ifndef LEN_UUID
#define LEN_UUID 64
#endif

#ifndef MAX_SCHEDULE
#define MAX_SCHEDULE 8
#endif

#ifndef MAX_TIMESLOTNUM
#define MAX_TIMESLOTNUM	16
#endif

#ifndef MAX_AREA_COUNT
#define MAX_AREA_COUNT				16
#endif

#ifndef MAX_WEEK_DAYS
#define MAX_WEEK_DAYS   7
#endif

#define LENGTH_IPV4					16	
#define LENGTH_IPV6					32
#define LENGTH_IPV6_V1				64
#define LENGTH_SUB_MASK				16
#define LENGTH_MAC_ADDR     		18
#define MAX_IPADDRESS_LEN			64

#define MAX_QUERY_PAGE_COUNT					20
#define MAX_QUERY_VCA_CONDITION					32
#define MAX_VCA_FILE_COUNT						5
#define MAX_VCA_ATTR_COUNT						32
#define MAX_QUERY_LIST_COUNT					32

#define MAX_IP_FILTER_NUM				48
#define MAX_IPV6_PACKAGE_FILTER_NUM		16

#ifndef MAIN_STREAM
#define MAIN_STREAM								0
#endif

#ifndef SUB_STREAM
#define SUB_STREAM								1
#endif

#define BOUNDAY_MAIN							10000
#define BOUNDAY_SUB								1000000

#define FACE_MAX_PAGE_COUNT						20
#define FACE_MAX_KEY_COUNT_OLD					33
#define FACE_MAX_KEY_COUNT						300
#define FACE_MAX_FEATURE_COUNT					10
#define FACE_MAX_RECT_POINT_COUNT				10

////1:channel name (text) 2:date and time 3:logo color 4:additional characters 5:Special for traffic 6:Traffic composite picture 7:face overlay OSD
#define COMMON_OSD_TYPE_CHANNEL     1
#define COMMON_OSD_TYPE_DATETIME    2
#define COMMON_OSD_TYPE_LOGOCOLOR   3
#define COMMON_OSD_TYPE_ADDITION    4
#define COMMON_OSD_TYPE_ITS         5
#define COMMON_OSD_TYPE_ITSMIX      6
#define COMMON_OSD_TYPE_FACEOSD     7
#define MAX_COMMON_OSD_TYPE         8

typedef struct
{
	unsigned short 		iYear;   				/* Year */
	unsigned short 		iMonth;  				/* Month */
	unsigned short 		iDay;    				/* Day */
	unsigned short 		iHour;   				/* Hour */
	unsigned short 		iMinute; 				/* Minute */
	unsigned short 		iSecond; 				/* Second */
} NVS_FILE_TIME,*PNVS_FILE_TIME;

typedef struct tagQueryChanNo
{
	int 				iChanNo;
	int 				iStream;
}QueryChanNo, ChannelList,*PChannelList,*PQueryChanNo;

typedef struct tagNetFileQueryVca
{
	int					iSize;				//structure size				
	int					iChanCount;         //number of channels
	int					iChanSize;			//structure QueryChanNo size
	QueryChanNo*		pChanList;			//Channel list
	int					iVcaCount;			//Number of intelligent analysis algorithms
	int					iVcaList[MAX_QUERY_LIST_COUNT];		//List of Smart Analysis Algorithms
	NVS_FILE_TIME		tBegTime;			//Starting time
	NVS_FILE_TIME		tEndTime;			//End Time
	int					iPageCount;			//page size
	int					iPageNo;			//page number
	int					iFileType;			//file type, 0:all,1:video,2:picture
	int					iConditionCount;	//number of query conditions, max 32, When the value is 0, it means query all
	char				cQueryCondition[MAX_QUERY_VCA_CONDITION][LEN_256];	
/*
   When Insight Type is 9: 
	cQueryCondition[0]:Indicates search type 0-Search by feature,1-Retrieve by event,2-Search by image;
	cQueryCondition[1]:When cQueryCondition[0] is 0, indicate age,1-juvenile,2-youth,3-middle aged,4-elderly;
					   When cQueryCondition[0] is 1, 1-Face Detection 2-face comparison 3-stranger 4-frequency 5-duration;
	cQueryCondition[2]:When cQueryCondition[0] is 0, show gender,1-male,2-Female,3-unknown; When cQueryCondition[0] is 2, Indicates an operation 1-Inquire 2-get results;
	cQueryCondition[3]:When cQueryCondition[0] is 0, indicate the nation,1-Han nationality,2-minority; When cQueryCondition[0] is 2, Indicates the picture type, 1-specified file 2-Select file from face library;
	cQueryCondition[4]:When cQueryCondition[0] is 0, Indicate name; When cQueryCondition[0] is 2, cQueryCondition[2] is 1 cQueryCondition[3] is 1, Indicates the image name; When cQueryCondition[0] is 2, cQueryCondition[2] is 1, cQueryCondition[3] is 2 face gallery images Id;
	cQueryCondition[5]:When cQueryCondition[0] is 0, means wearing glasses 0-reserved,1-wear2-not worn When cQueryCondition[0] is 2, cQueryCondition[2] is 1, Indicates similarity
	cQueryCondition[6]:When cQueryCondition[0] is 0, Indicates wearing a mask 0-reserved,1-wear,2-not worn When cQueryCondition[0] is 2, cQueryCondition[2] is 1, Indicates the sorting method 0-Sort by time 1-Sort by similarity
   When iVcaType is 22
	cQueryCondition[0]:express goal,0x7FFFFFFF-all,1-people,2-other,3-car
	cQueryCondition[1]:Representation type, 0x7FFFFFFF-all,1-Perimeter - Invasion,2-perimeter - leave,3-tripwire
   When iVcaType is 23
	cQueryCondition[0]:Indicates the license plate number
   When iVcaType is 30
	cQueryCondition[0]:Indicates the color of the helmet, 0x7FFFFFFF-all,1-red,2-yellow,3-blue,4-white,5-other
	cQueryCondition[1]:Indicates that the helmet is not worn,0-reserved,1-wear,2-not worn
  */
}NetFileQueryVca, *pNetFileQueryVca;

typedef struct tagVcaFileAttr
{
	int					iFileIndex;				//Serial number: When there are multiple pictures, each picture is assigned a serial number, starting from 10001, and the serial number can be checked.
	char				cFileName[LEN_256];		//image name
	int					iFileSize;				//image name
	int					iFileType;				//Image type:1-Small image, 2-Large image
	int					iReserve;				//reserved text
	char				cReserve[LEN_64];		//reserved text
}VcaFileAttr, *pVcaFileAttr;

typedef struct __tagVcaTPoint
{
	int iX;
	int	iY;
} vca_TPoint;

typedef struct __tagVca_TLine
{
	vca_TPoint 	stStart;
	vca_TPoint 	stEnd;
} vca_TLine;						//	sizeof = 2*8 = 16

#ifndef VCA_MAX_POLYGON_POINT_NUM
#define VCA_MAX_POLYGON_POINT_NUM				16	//The maximum number of points allowed per polygon
#endif
typedef struct __tagVca_TPolygon
{
	int 		iPointNum;
	vca_TPoint 	stPoints[VCA_MAX_POLYGON_POINT_NUM];   
} vca_TPolygon;						//	sizeof = 16*8+4 = 132 

#ifndef VCA_MAX_POLYGON_POINT_NUMEX
#define VCA_MAX_POLYGON_POINT_NUMEX				32	//Max Tripwire Points Number
#endif
typedef struct __tagVca_TPolygonEx
{
	int 		iPointNum;
	vca_TPoint 	stPoints[VCA_MAX_POLYGON_POINT_NUMEX];   
} vca_TPolygonEx;

typedef struct __tagTPoint
{
	int iX;
	int	iY;
} TPoint;

typedef struct tagCommonRECT 
{ 
	int left; 
	int top; 
	int right; 
	int bottom; 
} CommonRECT, *pCommonRECT;

typedef struct tagNetFileQueryVcaResult
{
	int					iSize;
	int					iChanNo;
	int					iFileAttrCount;
	VcaFileAttr			tFileAttr[MAX_VCA_FILE_COUNT];

	int					iTotal;
	int					iCurPageCount;
	int					iItemIndex;
	int					iFileType;
	int					iVcaType;
	NVS_FILE_TIME		tBegTime;
	NVS_FILE_TIME		tEndTime;
	
	int					iExAttrCount;
	char				cExAttr[MAX_VCA_ATTR_COUNT][LEN_256];
}NetFileQueryVcaResult, *pNetFileQueryVcaResult;

typedef struct tagIpcDevAttr
{
	int					iSize;
	int					iType;
	int					iParam;
}IpcDevAttr, *pIpcDevAttr;


typedef struct tagUniqueAlertAlarmStatClr
{
	int					iSize;
	int					iSceneId;
	int					iTypeEnable[LEN_32];	//Whether the current alert event needs to eliminate the state of the alarm
	int					iEventNo;
}UniqueAlertAlarmStatClr,*pUniqueAlertAlarmStatClr;

typedef struct tagITS_LightStatus
{
	int					iSize;
	int					iLaneNo;
	int					iLightType;
	int					iStatus;
}ITS_LightStatus, *pITS_LightStatus;

typedef struct tagNetBitRate
{
	int					iSize;
	int					iMaxBw;					//NIC maximum capacity bandwidth
	int					iMaxRxBw;				//maximum access bandwidth
	int					iMaxTxBw;				//maximum forwarding bandwidth
} NetBitRate, *pNetBitRate;

typedef struct tagSipLocalServer
{
	int					iSize;
	int					iServerPort;			//local server port,default 5060
	char				cServerID[LEN_64];		//local server ID
	int					iHeartBeatInterval;		//heart beat interval,Unit: s
	int					iHeartBeatTimes;		//heart beat times
} SipLocalServer, *pSipLocalServer;

#define MAX_MACFILTER_COUNT			32
#define MAC_FILTERTYPE_DISAUTH		0			//Disable MAC authentication
#define MAC_FILTERTYPE_DISACCESS	1			//Disable MAC access
#define MAC_FILTERTYPE_ALLOWACCESS	2			//Allow MAC access
typedef struct tagMacAddrFilter
{
	int					iSize;
	int					iFilterType;			//filter type:0-Disable MAC authentication; 1-Disable MAC access; 2-Allow MAC access
	int					iMacCount;				//mac count,supports up to 32 different MAC addresses
	char				cMacAddr[MAX_MACFILTER_COUNT][LEN_64];	//MAC address string
} MacAddrFilter, *pMacAddrFilter;


#define VPN_VIRNETCARD_TUN			0
#define VPN_VIRNETCARD_TAP			1

#define VPN_PROTOCOL_TCP			0
#define VPN_PROTOCOL_UDP			1

#define VPN_COMPRESS_DISABLE		0
#define VPN_COMPRESS_LZO			1
#define VPN_COMPRESS_LZ4V2			2

#define VPN_CERTIFICATE_AUTH		0
#define VPN_USERNAMEPWD_AUTH		1
#define VPN_CERT_NAMEPWD_AUTH		2

#define CERT_USAGE_DEFAULT			0
#define CERT_USAGE_CUSTOME			1
typedef struct tagVpnParam
{
	int					iSize;
	int					iEnable;				//Enable switch:0-disable openvpn, 1-enable openvpn
	char				cServerIp[LEN_64];		//VPN server address
	int					iServerPort;			//VPN server port
	int					iVirNetCardType;		//Virtual network card type:0-TUN, 1-TAP
	int					iProtoType;				//Transfer Protocol:0-TCP, 1-UDP
	int					iTlsEnable;				//Whether to enable ta.key attack defense:0-disable, 1-enable
	int					iCompress;				//Compression method:0-Not enabled; 1-LZO; 2-LZ4_V2
	int					iCipherType;			//Data encryption method
	int					iIdentifyType;			//verification method:0: Certificate authentication 1: User name password authentication 2: Certificate + username password
	char				cUserName[LEN_128];		//User name, valid when the authentication method is 1 or 2 and the length is <=32
	char				cPassword[LEN_128];		//The password is valid when the authentication method is 1 or 2. The password must be encrypted using the base64 algorithm. Password length <= 64 bytes
	int					iCertUsage;				//Certificate usage:0-factory default, 1-custom imported
} VpnParam, *pVpnParam;

typedef struct tagVpnLan
{
	int					iSize;
	int					iLanNo;					//Network card number
	int					iDhcpEnable;			//0-disable; 1-enable
	char				cIP[LEN_32];			//IPV4 IP address
	char 				cMask[LEN_32];			//IPV4 subnet mask
	char 				cGateway[LEN_32];		//IPV4 default gateway
	int					iMtu;					//Mtu value in the tunnel,range:500-65535
} VpnLan, *pVpnLan;

typedef struct tagVpnState
{
	int					iSize;
	int					iLanNo;
	int					iState;					//0: Not connected, 1:Connected
} VpnState, *pVpnState;

#define CHN_STATE_OFFLINE		0
#define CHN_STATE_ONLINE		1
#define CHNOFFLINE_RSN_USRPWDERR	1
#define CHNOFFLINE_RSN_IPBLOCKED	2			//IP is blocked
#define CHNOFFLINE_RSN_ACCTLOCK		3			//Account lockout
#define CHNOFFLINE_RSN_MAXCON		4			//Maximum number of connections
#define CHNOFFLINE_RSN_NETEXCP		5			//network anomaly
#define CHNOFFLINE_RSN_MAXBD		6			//Reach the NVR maximum bandwidth
#define CHNOFFLINE_RSN_CAPUPPER		7			//Performance cap
typedef struct tagChnOnlineState 
{
	int					iSize;
	int					iState;					//OnlineState :0-offline, 1-online
	int					iOffLineReason;			//the reason when the channel is offline
} ChnOnlineState, *pChnOnlineState;

typedef struct tagRetransInfo 
{
	int					iIndex;
	char				cIp[LEN_64];	
}RetransInfo, *pRetransInfo;

typedef struct tagITS_DevOffLine
{
	int					iSize;
	int					iDevType;
	int					iIOIndex;
}ITS_DevOffLine, *pITS_DevOffLine;
#define MAX_SDI_CUTAREA_POINT 15
typedef struct tagITSSDICUTAREA
{
	int iSize;
	int iSceneId;
	int iAreaType;
	int iEnabled;
	int iCount;
    vca_TPoint pcPoint[MAX_SDI_CUTAREA_POINT];
}ITS_SDICUTAREA,*pITS_SDICUTAREA;

#define MAX_REUPLOAD_COUNT 40
typedef struct tagITSREUPLOAD
{
	int iSize;
	int iPlatetype;
	int iReuploadNum;
	int iOrderID[MAX_REUPLOAD_COUNT];
}ITS_REUPLOAD, *pITS_REUPLOAD;

typedef struct tagITSREUPLOADRESULT
{
	int iSize;
	int iFailNum;
	int iOrderID[MAX_REUPLOAD_COUNT];
}ITS_REUPLOADRESULT, *pITS_REUPLOADRESULT;

typedef struct tagITSWHISTLESNAPSHOTRESULT
{
    int iSize;
    int iChannelNo;
    int iCapFrameNo;        //Ranges:1~10
    int iResult;            //0: reserved, 1: successful; 2: failed
}ITS_WHISTLESNAPSHOTRESULT, *pITS_WHISTLESNAPSHOTRESULT;

typedef struct tagBurnBackupStop
{
	int					iSize;
}BurnBackupStop,*pBurnBackupStop;

typedef struct tagSmdEncodeEnable
{
	int 				iEnable;
}SmdEncodeEnable, *pSmdEncodeEnable;

typedef struct tagSmdImageEnable
{
	int 				iEnable;
}SmdImageEnable, *pSmdImageEnable;

typedef struct tagSmdSceneEnable
{
	int 				iEnable;
}SmdSceneEnable, *pSmdSceneEnable;

typedef struct tagSmdAlarmArea
{
	int					iLeftMargin;
	int					iTopMargin;
	int					iRightMargin;
	int					iBottomMargin;
}SmdAlarmArea, *pSmdAlarmArea;

typedef struct tagVerificationCode
{
	char cVerificionCode[LEN_32];
}VerificationCode,*pVerificationCode;

#define MAX_VERSION_COUNT   3
typedef struct tagSnmpPara
{
	int                 iSize;
	int                 iEnable[MAX_VERSION_COUNT];
	int                 iPort;
	char                cReCommunity[LEN_33];
	char                cWrCommunity[LEN_33];
	char                cTrapAddr[LEN_16];
	int                 iTrapPort;
	char                cTrapCommunity[LEN_33];
	char                cReUser[LEN_33];
	int                 iReSecurity;
	int                 iReAuthAlg;
	char                cReAuthPwd[LEN_17];
	int                 iRePrivAlg;
	char                cRePrivPwd[LEN_17];
	char                cWrUser[LEN_33];
	int                 iWrSecurity;
	int                 iWrAuthAlg;
	char                cWrAuthPwd[LEN_17];
	int                 iWrPrivAlg;
	char                cWrPrivPwd[LEN_17];
}SnmpPara, *pSnmpPara;

//server type
#define SERVERTYPE_PRIVATE		(0)
#define SERVERTYPE_ONVIF		(1)
#define SERVERTYPE_PUSH			(2)
#define SERVERTYPE_RTSP			(3)
#define SERVERTYPE_28181GB		(4)
#define SERVERTYPE_LG			(1001)

typedef struct tagVCARule
{
	int					iSceneID;				//scene ID(0~15)
	int					iRuleID;				//rule ID(0~7)
	int					iValid;					//event valid, 0:invalid,1:valid
}VCARule,*pVCARule;

typedef struct __tagVca_TDisplayParam
{
	int					iDisplayRule;			//display Rule,0-display 1-Not display	
	int					iDisplayStat;			//alarm count display,0-display 1-Not display
	int					iColor;					//zone color,1-red 2-green 3-yellow 4-blue 5-Purple 6-cyan-blue 7-black 8-White,(defalit green)
	int					iAlarmColor;			//alarm zone color
}vca_TDisplayParam;	

typedef struct tagVCAColorTrack
{
	int					iSize;
	VCARule				tRule;
	vca_TDisplayParam	tDisplayParam;
	int					iDisplayTarget;
	int					iMaxSize;
	int					iMinSize;
	int					iCalibrationSize;
	int					iSensitiv;
	int					iTargetColor;
	int					iHue;
	int					iSaturation;
	int					iLightness;
	int					iZoomRate;
	int					iSearchTime;
	int					iSearchLoop;
}VCAColorTrack, *pVCAColorTrack;

#define MAX_DETECT_AREA_NUM			 8

typedef struct tagVCACommonPara
{
	int					iDevType;								//0-IPC,1-NVR
	VCARule				tRule;
	vca_TDisplayParam	tDisplayParam;
	int					iDisplayTarget;
	int					iMaxSize;
	int					iMinSize;
	int					iSensitivity;
	int					iRegionNum;
	vca_TPolygonEx		stPoints[MAX_DETECT_AREA_NUM];			//The number of vertices of the polygon area and coordinate
}VCACommonPara, *pVCACommonPara;

typedef struct tagVCAParaProcratorateDuty
{
	VCACommonPara		tVcaCommPara;
	int					iLeaveTime;
	int					iInvalidRegionNum;
	vca_TPolygonEx		stInvalidPoints[MAX_DETECT_AREA_NUM];
	vca_TPolygonEx		stPrisonerRegion;					//Prisoner Region
}VCAParaProcratorateDuty, *pVCAParaProcratorateDuty;

typedef struct tagVCAParaHeightLimit
{
	VCACommonPara		tVcaCommPara;
	int					iLimitTime;
}VCAParaHeightLimit, *pVCAParaHeightLimit;

typedef struct tagVCANewDuty
{
	VCACommonPara		tVcaCommPara;
	int					iLeaveTime;
	int					iDutyNum;
}VCAParaNewDuty, *pVCAParaNewDuty;

typedef struct tagVCAAbnormalNum
{
	VCACommonPara       tCommonInfo;
	int                 iReferNum;
	int                 iMode;
	int                 iLeaveTime;
	int			        iInvalidRegionNum;
	vca_TPolygonEx		stInvalidPoints[MAX_DETECT_AREA_NUM];	
}VCAAbnormalNum, *pVCAAbnormalNum;

typedef struct tagVcaArmTouch
{
	VCACommonPara       tCommonInfo;
	int                 iTimeMin;
	int			        iInvalidRegionNum;
	vca_TPolygonEx		stInvalidPoints[MAX_DETECT_AREA_NUM];	
}VcaArmTouch, *pVcaArmTouch;

typedef struct tagVcaNewFight
{
	VCACommonPara       tCommonInfo;
	int                 iTimeMin;
	int			        iInvalidRegionNum;
	vca_TPolygonEx		stInvalidPoints[MAX_DETECT_AREA_NUM];	
}VcaNewFight, *pVcaNewFight;

typedef struct tagVcaStillDect
{
	VCACommonPara       tCommonInfo;
	int                 iStillTime;
	int			        iInvalidRegionNum;
	vca_TPolygonEx		stInvalidPoints[MAX_DETECT_AREA_NUM];	
}VcaStillDect, *pVcaStillDect;

typedef struct tagVCAParaGetUp
{
	VCACommonPara		tCommonPara;
	vca_TLine			tLinePoins;
}VCAParaGetUp, *pVCAParaGetUp;

typedef struct tagVCAParaSlipUp
{
	VCACommonPara		tCommonPara;//The Slip Up algorithm has only one region.The default value iRegionNum=1.
	int     			iHeightMax;	
}VCAParaSlipUp, *pVCAParaSlipUp;

typedef struct tagVCAParaLeaveBed
{
	VCACommonPara		tCommonPara;
	int     			iLeaveTime;	
}VCAParaLeaveBed, *pVCAParaLeaveBed;

typedef struct tagVCAParaSleep
{
	VCACommonPara		tCommonPara;
	int     			iSleepTime;	
	int					iInvalidRegionNum;
	vca_TPolygonEx		stInvalidPoints[MAX_DETECT_AREA_NUM];
}VCAParaSleep, *pVCAParaSleep;

#define		MAX_LOCAL_NVR_TARGET_NUM   4			//Up to 4 targets per area
#define		MAX_LOCAL_NVR_REGION_NUM   8			//Up to 8 areas
typedef struct tagTargetResult
{
	int				iAlarmState;
	int				iTargetID;
	int				iTargetType;//iEventType= 98,1 - person, 2- object (other) 3- car 4-sound 5-non-motor vehicle
	int				iLeft; 
	int				iTop; 
	int				iRight; 
	int				iBottom; 	
}TargetResult, *pTargetResult;

typedef struct tagRegionInfo
{
	int				iTargetNum;
	TargetResult	tTargetResult[MAX_LOCAL_NVR_TARGET_NUM];
}RegionInfo, *pRegionInfo;

typedef struct tagRegionInfoEx
{
	int				iTargetNum;
	int				iTargetBehavior[MAX_LOCAL_NVR_TARGET_NUM];//iEventType= 98,1 - invasion, 2- leave, 3- stay, 4- treble, 5- bass
	int				iTargetColor[MAX_LOCAL_NVR_TARGET_NUM];//iEventType=98, 1- red, 2- green, 3- yellow, 4- blue, 5- purple, 6- cyan, 7- black, 8- white, 9- Mosaic 10- gray 31- other
}RegionInfoEx, *pRegionInfoEx;

typedef struct _tagDayScheduleTime
{
	int  				iStartHour;
	int  				iStartMin;
	int  				iStopHour;
	int  				iStopMin;
	int  				iEnable;			
}DayScheduleTime,*PDayScheduleTime;

#define MAX_DAYS								7
#define MAX_EXTRA_SCHEDULE_TIME_SEGMENT			16
typedef struct _tagExtraAlarmSchedule
{
	int					iSize;
	int					iSceneID;
	int					iAlarmType;
	int					iWeekday;						
	int					iParam1;
	int					iParam2;
	int					iSegmentNum;
	DayScheduleTime		tTimeSegment[MAX_EXTRA_SCHEDULE_TIME_SEGMENT];		
}ExtraAlarmSchedule, *PExtraAlarmSchedule;


//faceParam
#define FACE_CMD_MIN								0	
#define FACE_CMD_EDIT								(FACE_CMD_MIN + 0x00)
#define FACE_CMD_DELETE								(FACE_CMD_MIN + 0x01)
#define FACE_CMD_QUERY								(FACE_CMD_MIN + 0x02)
#define FACE_CMD_MODEL								(FACE_CMD_MIN + 0x03)
#define FACE_CMD_LIB_EDIT							(FACE_CMD_MIN + 0x04)
#define FACE_CMD_LIB_DELETE							(FACE_CMD_MIN + 0x05)
#define FACE_CMD_LIB_QUERY							(FACE_CMD_MIN + 0x06)
#define FACE_CMD_FEATURE_QUERY						(FACE_CMD_MIN + 0x07)
#define FACE_CMD_FEATURE_CALC						(FACE_CMD_MIN + 0x08)
#define FACE_CMD_CUT								(FACE_CMD_MIN + 0x09)
#define FACE_CMD_CUT_QUERY							(FACE_CMD_MIN + 0x0A)
#define FACE_CMD_TASK_CREATE						(FACE_CMD_MIN + 0x0B)
#define FACE_CMD_TASK_FREE							(FACE_CMD_MIN + 0x0C)
#define FACE_CMD_LIB_IMPORT							(FACE_CMD_MIN + 0x0D)
#define FACE_CMD_SEARCH								(FACE_CMD_MIN + 0x0E)
#define FACE_CMD_LIB_SYNC_START						(FACE_CMD_MIN + 0x0F)
#define FACE_CMD_LIB_SYNC_STATUS					(FACE_CMD_MIN + 0x10)
#define FACE_CMD_CUT_EX								(FACE_CMD_MIN + 0x11)
#define FACE_CMD_SEARCH_SNAP						(FACE_CMD_MIN + 0x12)
#define FACE_CMD_SEARCH_SNAP_PROCESS				(FACE_CMD_MIN + 0x13)
#define FACE_CMD_SEARCH_SNAP_RESULT 				(FACE_CMD_MIN + 0x14)
#define FACE_CMD_ALARM_PARAM						(FACE_CMD_MIN + 0x15)
#define FACE_CMD_LIB_CLEAR							(FACE_CMD_MIN + 0x16)
#define FACE_CMD_MAX								(FACE_CMD_MIN + 0x17)	

typedef struct tagFaceReply
{
	int					iSize;					//structure size
	int					iLibKey;				//face database key value,iLibKey>0	  
	int 				iFaceKey;				//image key value,iFaceKey>0 
	int					iOptType;				//0-Add face 1-Edit face 2-Delete face 3-Add face library 4-Edit face library 5-Delete face library 6-Face modeling 7-Query face library
												//8-Query face 9-Face attribute query 10-Face attribute extraction 11-Deduct face 12-Search base image by image 13-Synchronize face database 14-Query the status of synchronized face database
												//15-Search and capture pictures by image 16-Copy and migrate face database 17-Face database unlock password verification 18-Face feature value comparison
	int					iResult;				//0-success, 1-system ready 2-failure 3-out of maximum range 4-system is deleting 5-system is deducting face 
												//6-The system is performing the image search and capture operation 7-The password is incorrect
												//10- The base inventory being cleared or deleted cannot be added 11- Insufficient storage space on system disk
	char				cLibUUID[LEN_UUID];		//The ID of the face database on the platform
	char				cFaceUUID[LEN_UUID];	//The picture corresponds to the ID on the platform
	int					iDelLibProgress;		//It is valid when iResult=4, it indicates the progress of face database deletion, the value range is 0-100
												//Valid when iResult=6, it means that the search progress is captured by image search, the value range is 0-100
												/*Valid when iOptType=0 && iResult=2, the returned result is as follows
													1:The face database does not exist
													2:Failed to pause Insight
													3: Equipment is being upgraded and intercom
													4: Failed to add database
													5:generate image error
													6:Modeling error --- Modeling picture does not meet the requirements
													7:Modeling error --- Modeling image algorithm did not detect faces
													8:Modeling error---after the face detection expansion of the modeled image exceeds 1280*736
													9:Modeling error - the format and content of the image do not match
													10:Modeling error---Failed to insert the modeled image into the algorithm database
													11:Modeling error --- Failed to delete the modeled image from the algorithm database
													12:Modeling error --- find the picture width and height error from the jpeg header information
													13: JPG conversion to YUV failed
													14: JPG conversion to ARGB failed
													15:Invalid feature data
													16:The algorithm returns an error
													17:VGS zoom failed                                                     
													18: Modeling error---Failed to get video frame
													19: VGS Local zoom or original image zoom failed
												*/
}FaceReply,*pFaceReply;

typedef struct tagFaceInfo
{
	int					iSize;					//structure size
	int					iLibKey;				//face database key value,iLibKey>0 (iLibKey is 0, and cLibUUID is empty, it means query all libraries)
	int 				iFaceKey;				//image key value, iFaceKey>0
	int					iCheckCode;				//file check code,Valid when iFaceKey=0, used to verify face images
	int					iFileType;				//file extension type,Valid when iFaceKey=0,0-jpg,1-png  
	int					iModeling;				//Whether to model: 0-no modeling, 1-modeling: Send 1 when importing a single sheet, send 0 when importing a batch
	char				cName[LEN_64];			//name
	int					iSex;					//Gender: 0-unknown, 1-male, 2-female
	char				cBirthTime[LEN_16];		//date of birth, the format is:2017-04-04,up to 16 bytes
	int					iNation;				//Nationality, according to the national standard code (see the national code table)
	int					iPlace;					//Birthplace, the high 16 digits represent the province, and the low 16 digits represent the city; (See the provincial and city code table) Assign values according to the national administrative division code, 0 means unknown
	int					iCertType;				//Document type, 0-unknown, 1-ID card, 2-military ID, 3-passport, 4-employee number
	char				cCertNum[LEN_64];		//license number
	int					iOptType;				//Operation Type: 1=Add, 2=Modify, 3=Copy, 4=Migrate
	char				cLibUUID[LEN_UUID];		//The ID of the face database on the platform, if not empty, this field shall prevail
	char				cFaceUUID[LEN_UUID];	//The picture corresponds to the ID on the platform, if it is not empty, this field shall prevail
	char				cLibVersion[LEN_64];	//Face database version number
	char				cVerifyCode[LEN_64];	//Picture check code, picture file MD5
	int					iTaskId;				//Transaction ID, valid for basemap search
	char				cFileName[LEN_256];		//image name, base image name
	int					iSimilar;				//similarity,0-100(Search for the similarity in the base image with the image)
	int					iCountry;				//Country, by country and region ISO 3166-1 code table (see numbers)
	char				cAddress[LEN_64];		//address
	char				cCompany[LEN_64];		//company
	int					iFaceObjScoreLevel;		//Facial target rating levels, 10- low, 20- medium, 30 high
	int					iFaceObjScore;			//Facial target rating, 0-100
}FaceInfo,*pFaceInfo;

typedef struct tagFaceEdit
{
	int					iSize;					//structure size
	int					iChanNo;				//channel number, starting from 0
	char				cFacePic[LEN_256];		//Enter the name of the image you want to edit
	FaceInfo			tFace;					//image information
}FaceEdit,*pFaceEdit;

typedef struct tagFaceDelete
{
	int					iSize;					//structure size
	int					iChanNo;				//Channel number starts from 0
	int					iLibKey;				//face database key value,iLibKey>0	  
	int 				iFaceKey;				//image key value, iFaceKey>0
	char				cLibUUID[LEN_UUID];		//The ID of the face database on the platform, if not empty, this field shall prevail
	char				cFaceUUID[LEN_UUID];	//The picture corresponds to the ID on the platform, if it is not empty, this field shall prevail
}FaceDelete,*pFaceDelete;

typedef struct tagFaceQuery
{
	int					iSize;					//structure size
	int					iChanNo;				//channel number, starting from 0
	int					iPageNo;				//page number,iPageNo>=0
	int					iPageCount;				//Current page number,iPageSize>=0
	int					iLibKey;				//face database key value,iLibKey>0(iLibKey is 0, and cLibUUID is empty, it means query all libraries)
	int 				iModeling;				//Modeling status, 0-modeling succeeded, 1-modeling failed, 2-unmodeled
	char				cName[LEN_64];			//Name
	int					iSex;					//Gender, 0-unknown, 1-male, 2-female
	char				cBirthStart[LEN_16];	//Date of birth query start time, the format is:2017-04-04
	char				cBirthEnd[LEN_16];		//Date of birth query end time, the format is:2017-04-04
	int					iNation;				//Nationality, by national standard code
	int					iPlace;					//Birthplace, the high 16 digits represent the province, and the low 16 digits represent the city; 
												//Assign values according to the national administrative division code, 0 means unknown (see the provincial city code table)
	int					iCertType;				//Document type, 0-unknown, 1-ID card, 2-military ID, 3-passport, 4-employee number
	char				cCertNum[LEN_64];		//license number
	char				cLibUUID[LEN_UUID];		//The ID of the face database on the platform
	char				cLibPwd[LEN_64];		//library password
	int					iCountry;				//country
	char				cAddress[LEN_64];		//address
	char				cCompany[LEN_64];		//company
	int					iFaceObjScoreLevel;		//Facial target rating levels, 10-low, 20-medium, 30-high
}FaceQuery,*pFaceQuery;

typedef struct tagFaceQueryResult
{
	int					iSize;					//structure size					
	int					iChanNo;				//channel number, starting from 0
	int					iTotal;					//total number
	int					iPageNo;				//page number, starting from 0
	int					iPageCount;				//Current page number
	int					iIndex;					//Sequence number within the page number, starting from 0
	FaceInfo			tFace;					//face information structure
}FaceQueryResult,*pFaceQueryResult;

typedef struct tagFaceLibInfo
{
	int					iSize;					//structure size
	int					iLibKey;				//face database key value, iLibKey=0 Indicates adding face library,>0 Indicates to modify the face database  
	char				cName[LEN_64];			//face database name
	int					iThreshold;				//face database threshold
	char				cExtrInfo[LEN_64];		//Additional Information
	int					iAlarmType;				//Whether to upload identification information, 0-no upload, 1-upload
	int					iOptType;				//Operation type, 1--add face database, 2--modify face database, 3--lock password verification, 4--modify front-end similarity through NVR
	char				cLibUUID[LEN_UUID];		//The ID of the face database on the platform, if not empty, this field shall prevail
	char				cLibVersion[LEN_64];	//Face database version number
	int					iLibType;				//Facial database types, 0-regular facial database, 1-stranger database
	int					iLibPicCnt;				//The number of images in the facial database
	int					iModelPicCnt;			//The number of modeled images in the facial database
}FaceLibInfo,*pFaceLibInfo;

typedef struct tagFaceLibEdit
{
	int					iSize;					//structure size
	int					iChanNo;				//channel number, starting from 0
	FaceLibInfo			tFaceLib;				//Face database information structure, if not empty, this field shall prevail
}FaceLibEdit,*pFaceLibEdit;

typedef struct tagFaceLibDelete
{
	int					iSize;					//structure size
	int					iChanNo;				//channel number, starting from 0
	int					iLibKey;				//face database key value,iLibKey>0
	char				cLibUUID[LEN_UUID];		//The ID of the face database on the platform
}FaceLibDelete,*pFaceLibDelete;

typedef struct tagFaceLibQuery
{
	int					iSize;			//structure size
	int					iChanNo;		//channel number, starting from 0
	int					iPageNo;		//current page number, starting from 0
	int					iPageCount;		//current page size
}FaceLibQuery,*pFaceLibQuery;

typedef struct tagFaceLibQueryResult
{
	int					iSize;			//structure size
	int					iChanNo;		//channel number, starting from 0
	int					iTotal;			//The total number of
	int					iPageNo;		//current page number, starting from 0
	int					iIndex;			//Sequence number within the page number, starting from 0
	int					iPageCount;		//current page size
	FaceLibInfo			tFaceLib;		//face database information structure
}FaceLibQueryResult,*pFaceLibQueryResult;


typedef struct tagFaceModeling
{
	int					iSize;			//structure size
	int					iChanNo;		//channel number, starting from 0
	int					iType;			//Modeling type, 0-single modeling, 1-batch modeling (unmodeled face), 2-batch modeling (all faces), 3-cancel modeling
	int					iLibKey;		//face database key value,iLibKey>0
	int					iFaceNum;		//Modeling progress
	int					iFaceKey[FACE_MAX_PAGE_COUNT];	//image key value
}FaceModeling,*pFaceModeling;

typedef struct tagFaceModeResult
{
	int					iSize;			//structure size
	int					iChanNo;		//channel number, starting from 0
	int					iType;			//Modeling type, 0-single modeling, 1-batch modeling (unmodeled face), 2-batch modeling (all faces), 3-cancel modeling
	int					iLibKey;		//face database key value,iLibKey>0
	int					iFaceKey;		//image key value
	char				cName[LEN_64];	//Name
	int					iRetsult;		//Modeling results: 0-successful, 1-system busy, 2-image format error, 3-no face, 4-multiple faces 5-low quality
	int					iTotal;			//total number of models:iTotal>=0
	int					iIndex;			//Modeling progress, number of attempts to model
}FaceModeResult,*pFaceModeResult;


typedef struct tagFaceFeatureQuery
{	
	int					iSize;					//structure size
	int					iChanNo;				//channel number, starting from 0
	int					iLibKey;				//face database key value,iLibKey>0
	int					iFaceKey;				//image key value
	char				cLibUUID[LEN_UUID];		//The ID of the face database on the platform, if not empty, this field shall prevail
	char				cFaceUUID[LEN_UUID];	//The picture corresponds to the ID on the platform, if it is not empty, this field shall prevail
}FaceFeatureQuery,*pFaceFeatureQuery;

typedef struct tagFaceFeatureCalc
{	
	int					iSize;					//structure size
	int					iChanNo;				//channel number, starting from 0
	int					iCheckCode;				//File verification code, used to verify face pictures, 0 means no verification
	int					iPicType;				//file extension type:0-jpg,1-png
	char				cPicPath[LEN_256];		//Image path to extract face attributes
	char				cPicUUID[LEN_UUID];		//Image serial number
}FaceFeatureCalc,*pFaceFeatureCalc;

//Buckle face
typedef struct tagFaceCut
{	
	int					iSize;					//structure size
	int					iChanNo;				//channel number, starting from 0
	char				cCheckCode[LEN_64];		//File verification code, used to verify face picture MD5
	int					iTaskId;				//Transaction ID
	int					iPicType;				//file extension type:0-jpg,1-png
	char				cPicPath[LEN_256];		//The path of the image that needs to be cut
}FaceCut,*pFaceCut;

typedef struct tagFaceCutQuery
{
	int					iSize;					//structure size
	int					iChanNo;				//channel number, starting from 0
	int					iTaskId;				//Transaction ID
	int					iPageNo;				//page number
	int					iPageCount;				//page size
}FaceCutQuery,*pFaceCutQuery;


typedef struct tagFaceCutEx
{	
	int					iSize;					//structure size
	int					iChanNo;				//channel number, starting from 0
	char				cCheckCode[LEN_64];		//File verification code, used to verify face picture MD5
	int					iPicType;				//file extension type:0-jpg,1-png
	char				cPicPath[LEN_256];		//The path of the image that needs to be cut
	int					iPageNo;				//page number
	int					iPageCount;				//page size
}FaceCutEx,*pFaceCutEx;

typedef struct tagFaceCutQueryResult
{
	int					iSize;					//structure size
	int					iChanNo;				//channel number, starting from 0
	int					iTaskId;				//Transaction ID
	int					iTotal;					//Total number of cutouts
	int					iPageNo;				//page number
	int					iIndex;					//The current number, the maximum value is 20
	int					iPageCount;				//Current page number
	char				cFileName[LEN_256];		//Picture name, picture download go to the picture download agreement before
	CommonRECT			tFaceRect;				//Current facial region coordinates
}FaceCutQueryResult,*pFaceCutQueryResult;

//Search basemap by image (reply to query face information)
typedef struct tagFaceSearch
{
	int					iSize;				//structure size
	int					iChanNo;			//channel number, starting from 0
	int					iTaskId;			//Transaction ID
	char				cLibKey[LEN_64];	//The ID of the face database on the platform, if not empty, this field shall prevail
	char				cPicName[LEN_256];	//image name
	int					iSimilar;			//Similarity,0-100
	int					iPageNo;			//current page number, starting from 0
	int					iPageCount;			//Number of pages per page, maximum 20
	int					iLibKey;			//Library id, iLibKey>0 (iLibKey is 0, when cLibUUID is empty, it means query all libraries)
}FaceSearch,*pFaceSearch;

typedef struct tagFaceTaskFree
{
	int					iSize;				//structure size
	int					iTaskId;			//Transaction ID
}FaceTaskFree,*pFaceTaskFree;

#define MAX_FEATURE_DATA_LEN		(32*1024)

typedef struct tagFaceFeatureResult
{		
	int					iSize;					//structure size
	int					iChanNo;				//channel number, starting from 0
	int					iType;					//Extraction type: 1: Extract the feature of a single image, 2: Query the feature of the image
	int					iLibKey;				//Face library key value: When extracting a single image feature, the value is 0
	int					iFaceKey;				//Image key value: When extracting a single image feature, the value is 0
	char				cLibUUID[LEN_UUID];		//The ID of the face library on the platform: when extracting a single image feature, the value is 0
	char				cFaceUUID[LEN_UUID];	//The picture corresponds to the ID on the platform, or the picture serial number
	int					iFaceNum;				//number of faces
	int					iFaceRectCount[FACE_MAX_FEATURE_COUNT];		//Current number of face regions
	TPoint				tFaceRectPoint[FACE_MAX_FEATURE_COUNT][FACE_MAX_RECT_POINT_COUNT];	//Coordinates of the current face area
	int					iFaceDataLen[FACE_MAX_FEATURE_COUNT];	//The total length of the current face feature data
	char				cFaceData[FACE_MAX_FEATURE_COUNT][MAX_FEATURE_DATA_LEN];	//feature binary data
}FaceFeatureResult,*pFaceFeatureResult;

#define FACE_ALARM_DETECTION				0		//Face detection
#define FACE_ALARM_RECOGNITON_DISCERN		1		//Face recognition-Comparison alarm
#define FACE_ALARM_RECOGNITON_STRANGER		2		//Face recognition-Stranger alarm
#define FACE_ALARM_RECOGNITON_RATEN			3		//Face recognition-Frequency alarm
#define FACE_ALARM_RECOGNITON_DETENTION		4		//Face recognition-Stay alarm

typedef struct tagFaceAlarmParam
{
	int					iSize;					//structure size
	int					iChanNo;				//channel number, starting from 0
	int					iAlarmType;				//List of alarm types			
	int					iParam1;				//When iType=21,List of Smart Analytics for NVR
	int					iParam2;				//When iType=21, iParam1=3,4 representative time
	int					iParam3;				//When iType =21,iParam2=3,representation frequency
	char				cLibkey[LEN_64];		//face database key value
	int					iRecognition;			//Whether to upload identification information: 0-not supported, 1-not uploading, 2-uploading
	int					iSimilar;				//similarity:0--100
	int					iDevType;				//Equipment type:0-IPC,1-NVR	
	int					iEnable;				//Enable: 0-disable 1-enable
	char				cLibUUID[LEN_UUID];		//The ID list of the face database on the platform: UUID list, maximum 10, comma-separated
	int					iLibEnable;				//Face library enable list: 0-disable 1-enable, the number is the same as cLibUUIDList, separated by commas Example: 1,0,1
	int					iFreqGroup;				//Frequency statistics group number, 0- invalid group number, range 1-16 (only frequency alarms are valid, prioritize parsing this field, ignore iChannelNo)
	char				cFreqChannelList[LEN_256];	//Frequency associated channel number, separated by empty invalid commas. Example: 0,1,2,3 (only frequency alarms are valid)
	char				cLibUUIDStranger[LEN_UUID];		//The UUID (platform generated) for automatic stranger storage is empty - turn off automatic stranger storage
}FaceAlarmParam, *pFaceAlarmParam;

typedef struct tagFaceAlarmParamIn
{
	int					iSize;			//structure size
	int					iType;			//Face alarm type: 0--face detection, 1--comparison alarm, 2--stranger alarm, 3--frequency alarm, 4--detention alarm, 5: Behavioral Analysis--Boundary 6: Behavioral Analysis--Trip Line 7: Intelligent Detection 8: Number of People Statistics--Area Number Exceeded 9: Video Structured--Human Shape Detection 10: Video Structured--Vehicle Detection 11: Video Structured--Non Motor Vehicle Detection 12: Video Structured--License Plate Blacklist Matching 13: Video Structured--License Plate Whitelist Matching
	int					iRetCount;		//Enter the number of alarm information units to be acquired
}FaceAlarmParamIn, *pFaceAlarmParamIn;

#define  MAX_DETECTAREA_NUM 128
#define  MIN_POINT_NUM  3
typedef struct _tagDetectArea
{
	int				 	iSize;
	int              	iChannelNO;
	int              	iSceneID;
	int              	iStatus;//1-Start reporting detection area 2-Stop reporting detection area
	int                 iType; //0-Face detection 1-Flow velocity detection 2-Water level detection
}DetectArea, *pDetectArea;

typedef struct _tagDetectAreaResult
{
	int				  	iSize;
	int               	iChannelNO;
	int               	iSceneID;//0-127
	int               	iAreaNum;//3~32
	int               	iState;   //0-not set 1-set
	vca_TPolygonEx    	tPoint;
	int                 iAreaType;//0-Face detection 1-Flow velocity detection 2-Water level detection
}DetectAreaResult, *pDetectAreaResult;

typedef struct _tagDetectAreaFinish
{
	int				  	iSize;
	int               	iChannelNO;
	int               	iSceneID;
	int               	iAreaNum; 
	int               	iAreaList[MAX_DETECTAREA_NUM];
	int                 iAreaType;//0-Face detection 1-Flow velocity detection 2-Water level detection
}DetectAreaFinish, *pDetectAreaFinish; 

#define MAX_PACK_AREA_LIST      16
#define MAX_PACK_NUM            8
typedef struct _tagDetectAreaListInfo
{
	int                 iPackNo;
	int                 iAreaList[MAX_PACK_AREA_LIST];
}DetectAreaListInfo, *pDetectAreaListInfo;

typedef struct _tagDetectAreaFinishEx
{
	int				  	iSize;
	int               	iChannelNO;
	int               	iSceneID;
	int               	iAreaNum; 
    DetectAreaListInfo  tInfo[MAX_PACK_NUM];
	int                 iAreaType;//0-Face detection 1-Flow velocity detection 2-Water level detection
}DetectAreaFinishEx, *pDetectAreaFinishEx;

typedef struct _tagDetectPara
{
	int 				iSize;						//size of struct
	int 				iChannelNo;
	int 				iSceneID;
	int 				iDetectLoop;
	int 				iDetectTime;
} DetectPara, *pDetectPara;


typedef struct _tagSetDetectArea
{
	int            		iSize;						//size of struct
	int            		iChannelNO;
	int            		iSceneID;
	int            		iAreaNum;
	int            		iOperationType; 
	vca_TPolygonEx 		tPoints;
} SetDetectArea, *pSetDetectArea; 

#define  PICTURE_TYPE_CUSTOMIZE			0
#define  PICTURE_TYPE_HEAD_PHOTO		1
#define  PICTURE_TYPE_HALFBODY_PHOTO	2
#define  PICTURE_TYPE_FULLBODY_PHOTO	3
typedef struct _tagVcaTargetPicture
{
	int					iSize;				//size of struct
	int 				iTargetPictureType; //Target image type  0-customize 1-Head Photo 2-Half-body Photo 3-Full-body Photo
	int					iPictureWidth;		//Picture Width(1~5) When iTargetPictureType=0,This param is available.
	int					iFaceHeight;		//Face Height(1~3)	 When iTargetPictureType=0,This param is available.
	int					iBodyHeight;		//Body Height(0~10)	 When iTargetPictureType=0,This param is available.
}VcaTargetPicture,*pVcaTargetPicture;

typedef struct _tagRainFallAlarmInfo
{
	int                 iSize;							//size of struct
	int                 iRainfallValue;     			//80,120,160(mm)
	int                 iAlarmTime;         			//Alarm Time 1-600s
	int                 iRainTimeInter;     			//The Interval Of Rain Times
	int                 iUploadTime;        			//Default Upload Check Time (min)  
	int                 iModerateRainUploadTime;        //Moderate Rain Upload Check Time (min)
	int                 iHeavyRainUploadTime;           //Heavy Rain Upload Check Time(min)
	int                 iTorrentialRainUploadTime;      //Torrential Rain Upload Check Time (min)
	int                 iModerateRainThershold;         //Moderate Rain Thershold (mm/min) 
	int                 iHeavyRainThershold;            //Heavy Rain Thershold mm/min
	int                 iTorrentialRainThershold;       //Torrential Rain Thershold mm/min
	int	                iUploadType;					//Reporting method 0-reservation 1-event reporting 2-scheduled reporting
	int                	iInterval;						//Statistical time interval Range: 0-current changing rainfall, 60-86400, default: 3600, unit: second
}RainFallAlarmInfo, *pRainFallAlarmInfo;

#define DEFAULT_CHECKSTAND								1
#define DEFAULT_ALERTWATER								0
#define DEFAULT_ALARMLINKTIME							120
#define DEFAULT_UPLOADTIME								360
#define DEFAULT_FIRSTWATERLEVELUPLOADTIME				240
#define DEFAULT_SECWATERLEVELUPLOADTIME					120
#define DEFAULT_THIRDWATERLEVELUPLOADTIME				60
#define DEFAULT_FIRSTWATERLEVELTHERSHOLD				1
#define DEFAULT_SECWATERLEVELTHERSHOLD					5
#define DEFAULT_THIRDWATERLEVELTHERSHOLD				10
#define MAX_WATER_THERSHOLD_NUM							5

typedef struct _tagAlertWaterAlarmInfo
{
	int                 iSize;							//size of struct
	int                 iAlertWaterValue;			    //Alert Water Level Alarm Thershold
	int                 iAlarmLinkTime;					//Alarm Time 1-600s
	int					iSenceID;						//The ID Of Sence
	int                 iRuleID;					    //The ID Of Rule
	int                 iIsMainChannel;					//Whether Main Channel Or Not(0:NO; 1:Yes)
	int					iCheckStand;					//The Source Of Water Level Alarm Data
	int                 iDefaultUploadTime;             //Default Upload Check Time
	int                 iFirstWaterLevelUploadTime;     //The Upload Check Time Of First Water Level Change(min)
	int                 iSecondWaterLevelUploadTime;    //The Upload Check Time Of Second Water Level Change(min)
	int                 iThirdWaterLevelUploadTime;     //The Upload Check Time Of Third Water Level Change(min)
	int                 iFirstWaterLevelThershold;      //First Water Level Thershold(cm/h)
	int                 iSecondWaterLevelThershold;		//Second Water Level Thershold(cm/h)
	int                 iThirdWaterLevelThershold;		//Third Water Level Thershold(cm/h)
	int					iAlgorithmType;					//Algorithm Type
	int                 iWaterNum;                      //Alert Water Level Alarm Thershold num; 
	int                 iWaterAlarm[MAX_WATER_THERSHOLD_NUM]; //Alert Water Data;
	int                 iWaterLowValue;                 //
	int                 iWarnHighValue;                 //decline of the water level(superior limit)
	int                 iWarnLowValue;                  //decline of the water level(lower limit)
	int					iWaterFilterEnable;				//Water level removal jitter filtering Enable:0-Reverse, 1:Enable,2-unEnable
	int					iWaterFilterLevel;				//Water level removal jitter filtering Level:0-Reverse, 1-5 Level
	int					iWaterFilterTime;				//Water level removal jitter filtering Time :0-Reverse, 1-300 milliSecond
    int                 iThresholdEnable;               //Low water level threshold enable 0-hold, 1-enable, 2-disable
    int                 iThresholdLevel;                //The low water level threshold is valid when iThresholdEnable is 1, with a range of +- 10000000mm and a unit of mm					
	int					iAlarmHighAddEnable;			//Upper water level alarm addition interval enabled (0-Retain, 1-Enable, 2-disable)
	int					iAlarmHighAddInterval;			//Upper water level alarm interval (unit second (range 60s-86400s))
	int					iThresholdAddReportEnable;		//Enable water level exceeding upper limit threshold add reporting (0- reserved, 1- enabled, 2- not enabled)
	int					iThresholdAddReportValue;		//Threshold for add reporting water level exceeding upper limit (range+-10000000mm, unit: mm)
	int					iThresholdAddReportInterval;	//Time interval for add reporting water level exceeding upper limit threshold (unit: seconds, range: 5-86400)
	int					iThresholdGrowthRateEnable;		//Rate Alarm Enable					
	int					iThresholdGrowthRate;			//Rate Increase Alarm ThreShold
	int					iWaterCorrectVal;				//Water level correction value (range+-10000000mm, unit mm)				
	int					iWaterDotDegree;				//The decimal precision of water level data is 0 for retention, and greater than 0 for water level decimal places
}AlertWaterAlarmInfo, *pAlertWaterAlarmInfo;

#define MAX_PERIPHREAL_NUM       100
typedef struct tagIrrigationOverInfo
{
	int					iSize;							//Size Of Struct
	int					iType;							//Type Of Reporting Irrigation Info
	int					iLedEnable;						//Whether Overlying Led Or Not
	int 				iOsdEnable;						//Whether Overlying Video Or Not
    int               iSetFlag;                       //User Define Flag,0:Use Default name,1:Define
	char               cTypeName[LEN_32];              //User Define Content
	int               iPeripheralIndex;              //Peripheral No(1-100)
	int               iPeripheralType;               //periphreal type
}IrrigationOverInfo,*pIrrigationOverInfo;

#define   MAX_PERIPHERAL_PARA_COUNTER       4
typedef struct tagPeripheralPara
{
	int					iSize;							//Size Of Struct
	int					iComNo;							//Com Number
	int 				iPeripheralType;				//Peripheral Type
	int 				iPeripheralAddr;				//address code
	int					iParaCounter;					//Parameter Counter
	char 	         	cPeripheralPara[MAX_PERIPHERAL_PARA_COUNTER][LEN_256]; //Peripheral Parameter
}PeripheralPara,*pPeripheralPara;

#define IRRIGATION_TYPE_RAINFALL					1		//rainfall
#define IRRIGATION_TYPE_RAINDURATION				2		//rain duration
#define IRRIGATION_TYPE_WATERLEVEL					3		//water level
#define IRRIGATION_TYPE_SEDIMENT					4		//depth of water
#define IRRIGATION_TYPE_ALERTWATERLEVEL				5		//alert water level
#define IRRIGATION_TYPE_FLOWRATEVALUE				6		//Flow rate value
#define IRRIGATION_TYPE_BATTERYVOLTAGE				7		//Battery voltage value
#define IRRIGATION_TYPE_AIRPRESSURE 				8		//Air pressure
#define IRRIGATION_TYPE_WINDSPEED					9		//Wind speed
#define IRRIGATION_TYPE_WINDDIRECTION				10		//wind direction
#define IRRIGATION_TYPE_TEMPERATURE					11		//Temperature
#define IRRIGATION_TYPE_HUMIDITY					12		//Humidity
#define IRRIGATION_TYPE_ACIDITYANDALKAL				13     //AcidityAndalkal
#define IRRIGATION_TYPE_DISSOLVEOXYGEN				14     //Dissolve Oxygen
#define IRRIGATION_TYPE_OXYREDUCTION				15     //Oxygen Reduction
#define IRRIGATION_TYPE_GPS							16		//GPS
#define IRRIGATION_TYPE_RTX							17		//RTX
#define IRRIGATION_TYPE_TURBIDITY					18		//turbidity
#define IRRIGATION_TYPE_AMMONICA					19		//Ammonica
#define IRRIGATION_TYPE_WATERTEMP					20		//Water temp
#define IRRIGATION_TYPE_CONDUCTIVITY				21		//Conductivity
#define IRRIGATION_TYPE_OXYDEMAND					22		//Oxydemand
#define IRRIGATION_TYPE_NITROGEN					23		//Nitrogen
#define IRRIGATION_TYPE_PHOSPHORUS					24		//Phosphorus
#define IRRIGATION_TYPE_PRESSURE_WATERLEVEL			25     //Pressure water level gauge
#define IRRIGATION_TYPE_WATER_SPEED_FIELD			26     //Velocity field
#define IRRIGATION_TYPE_WATER_LEVELANDFLOW			27    //Flow
#define IRRIGATION_TYPE_CUMULATIVE_FLOW				28    //Cumulative flow
#define IRRIGATION_TYPE_COMBUSTIBLE_GAS				29    //Combustible gas
#define IRRIGATION_TYPE_OXYGEN						30    //Oxygen
#define IRRIGATION_TYPE_CARBON_MONOXIDE				31    //Carbon monoxide
#define IRRIGATION_TYPE_HYDROGEN_SULFIDE			32    //hydrogen sulfide
#define IRRIGATION_TYPE_VOLTAGE						33    //Voltage
#define IRRIGATION_TYPE_UNDER_VOLTAGE				34    //Under Voltage alarm status
#define IRRIGATION_TYPE_FLOAT_GAUGE_LEVEL			35    //Float level gauge
//36. Formaldehyde; 37. Ammonia; 38. Liquid level transmitter; 
#define IRRIGATION_TYPE_FORMALDEHYDE				36		//Formaldehyde
#define IRRIGATION_TYPE_AMMONIA						37		//ammonia
#define IRRIGATION_TYPE_LIQUID_LEVEL_TRANSMITER		38		//liquid level transmitter
#define IRRIGATION_TYPE_RAINFALL_BYTIME				39		//RainFall by time
#define IRRIGATION_TYPE_GENERATING_POWER			40		//Elec Power
#define IRRIGATION_TYPE_LOAD_POWER					41		//Load power
#define IRRIGATION_TYPE_SEEPAGE						42		//Seepage
#define IRRIGATION_TYPE_CHLOROPHYLL					43		//Chlorophyll
#define IRRIGATION_TYPE_CHROMATICITY				44		//Chromaticity
#define IRRIGATION_TYPE_TOTAL_ORGANIC_CARBON		45		//Total organic carbon
#define IRRIGATION_TYPE_BIO_OXYGENDEMAND			46		//Biochemical oxygen demand
#define IRRIGATION_TYPE_NITRITE						47		//Nitrite
#define IRRIGATION_TYPE_POTA_PERMAN_INDEX			48		//Potassium permanganate index
#define IRRIGATION_TYPE_COLORED_DISORGANIC			49		//Colored dissolved organic matter
#define IRRIGATION_TYPE_EXTINCTION_COEFFICIENT		50		//extinction coefficient
#define IRRIGATION_TYPE_TRANSPARENCY				51		//Transparency
#define IRRIGATION_TYPE_SUSPENDED_SOLIDS			52		//Suspended solids
#define IRRIGATION_TYPE_EUTROPHICATION_INDEX		53		//eutrophication index
#define IRRIGATION_TYPE_EVAPORATION_CAPACITY        54      //evaporation capacity
#define IRRIGATION_TYPE_OVERFLOW		            55		//Overflow
#define IRRIGATION_TYPE_WATER_STORAGE		        56		//water storage
#define IRRIGATION_TYPE_WATER_GAUGE_DATA		    57		//Water gauge reading
#define IRRIGATION_TYPE_WATER_OVERALERT_ALARM		58		//Over alert water level alarm status
#define IRRIGATION_TYPE_WATER_SPEED_PARAM   		59		//Flow velocity detection parameters
#define IRRIGATION_TYPE_RESERVE_CUSTOM_1   		    60		//Custom Data Type 1 (Reserved)
#define IRRIGATION_TYPE_RESERVE_CUSTOM_2   		    61		//Custom Data Type 2 (Reserved)
#define IRRIGATION_TYPE_RESERVE_CUSTOM_3   		    62		//Custom Data Type 3 (Reserved)
#define IRRIGATION_TYPE_RESERVE_CUSTOM_4   		    63		//Custom Data Type 4 (Reserved)
#define IRRIGATION_TYPE_RESERVE_CUSTOM_5   		    64		//Custom Data Type 5 (Reserved)
#define IRRIGATION_TYPE_RESERVE_CUSTOM_6   		    65		//Custom Data Type 6 (Reserved)
#define IRRIGATION_TYPE_RESERVE_CUSTOM_7   		    66		//Custom Data Type 7 (Reserved)
#define IRRIGATION_TYPE_RESERVE_CUSTOM_8   		    67		//Custom Data Type 8 (Reserved)
#define IRRIGATION_TYPE_RESERVE_CUSTOM_9   		    68		//Custom Data Type 9 (Reserved)
#define IRRIGATION_TYPE_RESERVE_CUSTOM_10   	    69		//Custom Data Type 10 (Reserved)
#define IRRIGATION_TYPE_WATER_ADDITION   		    70		//Water addition amount (for use with evaporator)
#define IRRIGATION_TYPE_WATER_GROWTH_RATE   	    71		//71: Growth rate
#define MAX_IRRIGATION_TYPE							72

#define IRRIGATION_PARA_SRC_ALGO				0		//algorithm acquisition
#define IRRIGATION_PARA_SRC_EXDEV				1		//peripheral acquisition

typedef union tagIrrigationPara8
{
	int        iWaterLevel;  //water level
	int        iRtxData;     //RTX Height
	int        iCommonData;
}IrrigationPara8, *pIrrigationPara8;

typedef union tagIrrigationPara9
{
	int        iValid;       //0:invalid; 1:valid
	int        iCruiseNum;   
	int        iCommonData;
}IrrigationPara9, *pIrrigationPara9;

typedef struct tagIrrigationPara
{
	int					iSize;
	int					iType;				//Irrigation type 1: rainfall;2: rainfall duration;3:water level;4:water depth;5:over warning water level value;6:flow velocity;7:remaining battery power;8:air pressure;9:wind speed;10:wind direction;11: temperature;12:humidity;13:pH;14:dissolved oxygen;15:redox;16:GPS;17:elevation;18:turbidity;19:ammonia nitrogen;20:water temperature;21:conductivity;22:chemical requirement oxygen;23:total nitrogen;24:total phosphorus;25:flow field;
	int					iValue;				//Param2 iType(1,3,4,5)-->Unit:mm;  iType(2)-->Unit:minute ;iType(6)-->Unit:mm/s;iType(7,12)-->Unit:%;
											//		 iType(8)-->Unit:hpa; iType(9)-->Unit:m/s; iType(10)-->Unit:angledegree;iType(11)-->Unit:degree centigrade ;	
	int					iSrc;				//Param3  0:algorithm acquisition; 1:peripheral acquisition;iType = 26,this means waterLevel
	int					iSceneID;			//Param4  Scene ID
	int					iRuleID;			//Param5  Rule ID
	NVS_FILE_TIME		tUploadTime;		//the time of data uploading
	int					iStationNum;		//Param7  the station No.(when the type is flowSpeed or WaterLevel)
	IrrigationPara8		tIrriParam8;		//Param8  when the type is flowspeed,this para represents cruise times;when the type is WaterLevel, it represents if data is valid
	IrrigationPara9		tIrriParam9;		//Param9  when the type is flowspeed,this para represents cruise times;when the type is WaterLevel, it represents if data is valid
	int					iTotalPointNum;		//Param10 (the total detect numbers)
	int					iCurrentPointNum;	//Param11 (the Current detect Number)
	int					iBaseNum;			//Param12 the distance of baseLine(when the type is flowSpeed)
	NVS_FILE_TIME		tRecordTime;		//start time of Record file(when the type is flowSpeed),other type use param13
	char				cFactoryID[LEN_64];	//Param14 Device ID, no more than 64 bytes
	int					iIrriParam6;		//Param6  when iType=26,means Detection area number
	int					iIrriParam13;		//Param13 when iType=26,means Pixel end abscissa
	int					iIrriParam15;		//Param15 when iType=26,means Pixel end ordinate
	int					iIrriParam16;		//Param16 when iType=26,means Start abscissa of the space point
	int					iIrriParam17;		//Param17 when iType=26,means Start ordinate of space point
	int					iIrriParam18;		//Param18 when iType=26,means Termination abscissa of space point
	int					iIrriParam19;		//Param19 when iType=26,means Spatial point end ordinate
	unsigned long long	ulLastTimeStamp;	//Param20 when iType=26,means Last frame timestamp
	unsigned long long	ulCurTimeStamp;		//Param21 when iType=26,means Current frame timestamp
	unsigned long long	ulIrriParam22;		//serial number
	int					iIrriParam23;
	int					iIrriParam24;
} IrrigationPara, *pIrrigationPara;

#define MAX_PERIPHREALTYPE_NUM   8
typedef struct tagPeriphrealParam
{
	int       iSize;             //PeriphrealNum structure size
	int       iPeriphrealType;    //Peripheral type
	int       iPeriphrealIndex;   //Peripheral serial number
}PeriphrealParam, *pPeriphrealParam;

typedef struct tagIrriFuncAssemble
{
	int							iSize;            //IrriFuncAssemble structure size
	int							iOsdType;         //Water Conservancy Character Overlay Type IRRIGATION_TYPE_RAINFALL--IRRIGATION_TYPE_UNDER_VOLTAGE
	int							iPeripheralCount;  //The number of peripherals, the range is [1-255], currently a character overlay type supports up to 8
	PeriphrealParam				tPeriphrealNum[MAX_PERIPHREALTYPE_NUM];
}IrriFuncAssemble, *pIrriFuncAssemble;

//add report dormancy type
#define IRRI_REPORT_DORMANCY_TYPE_LOW_POWER			1
#define IRRI_REPORT_DORMANCY_TYPE_SUPER_LOW_POWER	2
#define IRRI_REPORT_DORMANCY_TYPE_EXTREME_LOW_POWER	3
#define IRRI_REPORT_DORMANCY_TYPE_MAX				4
typedef struct tagIrriReportDormancy
{
	int							iSize;
	int							iDormancyType;  //Dormancy type 0：No Sleep   1：Low Power 2：Super Low Power 3：Extreme Low Power 
	int							iEnable;		//0-reservation，1-Enable，2-Unenable
	int							iWeekUpTime;	//Unit:s; 15-86400s
	int							iDorMancyTime;	//Unit:s; 15-86400s
}IrriReportDormancy, *pIrriReportDormancy;


#define  MAX_MANCAR_DETECT_AREA_COUNT  32
#define  MAX_MANCAR_DETECT_TRIPAREA_COUNT  12

#define ARI_PUSHMODE_SPEED_FIRST	1  //iPushMode Speed first
#define ARI_PUSHMODE_QUALITY_FIRST	2  //iPushMode Quality first
#define ARI_PUSHMODE_CUSTOM			3  //iPushMode custom
#define ARI_PUSHMODE_TIMING			4  //iPushMode Timing
#define ARI_PUSHMODE_TOUCHLINE		5  //iPushMode Touch line

#define ARI_SNAPMODE_ALL			1  //iSnapMode 1:snap all
#define ARI_SNAPMODE_QUALITY		2  //iSnapMode 2:snap high quality 
#define ARI_SNAPMODE_CUSTOM			3  //iSnapMode 3:custom
typedef struct tagVcaManCarDetectArithmetic
{
 	int				iSize;				//structure size
 	int				iSceneID;			//Scene id(0~15)
	int				iType;				//Structured algorithm model bit:0-Face,1-pedestrian,2-plate,3-motor vehicles,4-Non-motor vehicle
 	int				iSensitiv;			//Sensitivity(0~5)
 	int				iDisplayTarget;		//display target box, 0-not dispaly, 1-dispaly
 	int				iExposureBright;	//exposure light strength (0~255)
 	int				iDisplayRule;		//0-not display 1-display
 	int				iPushMode;			//push mode 0:reserved 1:Speed first 2:Quality first  3:custom 4:timing 5:Touch line	
 	int				iPushLevel;			//push level effect when iPushMode == 3;(0:reserved,1:fast 2:normal 3:slow)   effect when iPushMode == 4;(value is timing time. range 1~255)
 	int				iSnapMode;			//snap mode (0:reserved 1:snap all 2:snap high quality 3:custom)
 	int				iSnapTimes;			//Snap times(1~10)
 	int				iMinFaceSize;		//minimum face size(1~10000 percentage of image width,10000 indicates the width of entire screen)(This field is 0 and will not be processed.)
	int				iMinPlateSize;		//minimum plate size(1~10000 percentage of image width,10000 indicates the width of entire screen)(This field is 0 and will not be processed.)
 	int				iFaceQuality;		//Facial quality [0-100]
	int				iHumanQuality;		//Pedestrian quality  [0-100]
	int				iPlateQuality;		//Plate quality[0-100]
	int				iVehicleQuality;	//Motor vehicles quality[0-100]
	int				iCycleQuality;		//Non-motor vehicle quality[0-100]
	int				iBigbkimgQuality;	//Background image quality[0-100]
	int				iSmallimgQuality;	//Small image quality[0-100]
	int				iPointNum;			//polygon area vertex number(3~32)
 	TPoint			ptArea[MAX_MANCAR_DETECT_AREA_COUNT]; //x:y percentage of image width
 	int				iTripPointNum;		//Number of vertices of the strike line  effect when iPushMode == 5(0 or 2~12)
 	TPoint			ptTripArea[MAX_MANCAR_DETECT_TRIPAREA_COUNT]; //x:y percentage of image width
    int             iExposureType;      //Exposure Type 0-Reserve, 1-Long Frame, 2-Short Frame
    int             iExposureEnable;    //Exposure enable 0-disable, 1-enable
	int             iPlateAlarmType;    //License plate alarm type 0-reserved, 1-license plate blacklist alarm
	int             iDelayPushSpan;    //The delay time of the first push image Unit: milliseconds, supported values: 500, 1000, 2000
	int             iTimeSpace;    //Time interval unit: milliseconds, supported values: 100, 200, 300, 500, 1000, 2000
	int				iDefaultProvince;	//Default province for license plate (assigned by national administrative division code, 0 indicates unknown)
	int				iPlateExposureEnable;	//License Plate Exposure Enabled
	int				iPlateExposureBright;	//License Plate Exposure Brightness
	int				iPlateExposureTime;		//License Plate Exposure Time
}VcaManCarDetectArithmetic, *pVcaManCarDetectArithmetic;

typedef struct tagItsIpdWarningMsg
{
	int		iSize;
	int		iSceneId;
	int		iAreaId;
	char	cRoadName[LEN_64];
	char	cPlate[LEN_32];
	int		iPlateType;
	int		iCarType;
	int		iCapTime;
} ItsIpdWarningMsg, *pItsIpdWarningMsg;

typedef struct tagSelfTest
{
	int				iSize;			//structure size
	int				iType;			//Selftest type 1:complete self-test; 2:hardware self-test; 3:software self-test.
	int				iTestResult;	//Test result 1:success 2:failed
}SelfTest, *pSelfTest;

typedef struct tagNetTestPara
{
	int     		iTestType;		//NetWork Test Type 1:ping
	int				iCardNum;		//Card Number 0,Lan1; 1,Lan2 ....7,Lan8; 10000~10000+n:bond0~bondn
	char			cIp[LEN_16];	//Device Ip
	int             iPort;			//Port
	char            cReserve[LEN_64];
}NetTestPara, *pNetTestPara;

typedef struct tagNetTestResult
{
	int     		iTestType;	
	int				iCardNum;
	int   			iReachable;		//0:Reachable   1:unReachable
	int             iDelayTime;		//NetWork Delay Time(ms)
	int 			iLostRate;		//Lose Packet Rate[0, 100]
}NetTestResult, *pNetTestResult;

typedef struct tagLogNum
{
	int				iSize;			//structure size	
	int				iPara1;			//Maximum number of supported logs;
	int             iPara2;			//The current number of logs;
}LogNum, *pLogNum;


#define USERLOGONLOCK_TYPE_MIN			1
#define USERLOGONLOCK_TYPE_MAX			2
typedef struct tagUserLogonLockPara
{
	int				iSize;			//structure size	
	int				iEnable;		//0:reserved; 1:enabled; 2:not enabled
	int             iType;			//1:logon lock-time setting; 2, logon lock-Limit the number of logon
	int				iPara;			//iType=1,lock time;iType=2,Limit the number of logon
}UserLogonLockPara, *pUserLogonLockPara;

#define FACE_LIBSYNC_CHANLIST_COUNT			64

#define FACE_LIBSYNC_STATUS_START			20
#define FACE_LIBSYNC_STATUS_STOP			21
#define FACE_LIBSYNC_STATUS_DELETE			22	//delete sync task
#define FACE_LIBSYNC_STATUS_DELETE_IPCLIB	23	//delete ipc lib
#define FACE_LIBSYNC_STATUS_START_ADDTO		24  //start sync add to

//Set up synchronization front-end face database
typedef struct tagFaceLibSyncStart
{
	int					iSize;					//structure size
	int					iChanListArraySize;		//Number of channel lists to be synchronized
	int 				iChanList[FACE_LIBSYNC_CHANLIST_COUNT];	//Channel list
	int					iLibKey;				//face database key value
	char				cLibUUID[LEN_UUID];		//The ID of the face database on the platform, if not empty, this field shall prevail
	int					iStatus;				//Start status: 20 start, 21 stop, 22 delete task, 23 delete front-end face database
	int					iSame;					//similarity	0-100
}FaceLibSyncStart,*pFaceLibSyncStart;

//Get the status of the synchronized front-end face database
typedef struct tagFaceLibSyncQuery
{
	int					iSize;				//structure size
	int					iChanNo;			//Channel number, the value range depends on the device type, 0x7FFFFFFF represents all channels
	int					iQueryResultSize;	//when iChanNo=0x7FFFFFFF,iQueryResultSize=1;else iQueryResultSize is NVR's all channel number.
	int					iLibKey;			//face database key value
	char				cLibUUID[LEN_UUID];	//The ID of the face database on the platform, if not empty, this field shall prevail
}FaceLibSyncQuery,*pFaceLibSyncQuery;

//Get the status result of the synchronized front-end face database
typedef struct tagFaceLibSyncQueryResult
{
	int					iSize;						//structure size
	int					iChanNo;					//Channel number, the value range depends on the device type, 0x7FFFFFFF represents all channels
	int					iLibKey;					//face database key value
	char				cLibUUID[LEN_UUID];			//The ID of the face database on the platform, if not empty, this field shall prevail
	int					iState;						//sync status:0-unsync, 1-synching, 2-sync success, 3-sync failure, 4-to be sync
	int					iProcess;					//Percentage of progress: range:0-100
	int					iSuccNum;					//sync success num		
	int					iFailNum;					//sync failed num
}FaceLibSyncQueryResult,*pFaceLibSyncQueryResult;

#define SINGLE_PRTOCOL_SYNC_RESULT_MAX_NUM 10
//Get the detailed results of each basemap of the synchronization front-end face library (results of synchronization failure)
typedef struct tagFaceLibSyncResult
{
	int					iSize;						//structure size
	int					iChanNo;					//Channel number, the value range depends on the device type, 0x7FFFFFFF represents all channels
	int					iLibKey;					//face database key value
	char				cLibUUID[LEN_UUID];			//The ID of the face database on the platform, if not empty, this field shall prevail
	int 				iFaceKey;					//image key value, iFaceKey>0
	char				cFaceUUID[LEN_UUID];		//The picture corresponds to the ID on the platform, if it is not empty, this field shall prevail
	int					iSyncResult;				//Sync result:0 reserved, 1 synchronization success, 2 synchronization failure
}FaceLibSyncResult,*pFaceLibSyncResult;

typedef struct tagAlarmOutPortPara
{
	int					iSize;
	int					iMode;		//0:normally open, 1:normally close
	int				    iPulseWidth;
	int					iChanNo;	//0x7fffffff Local param
	int					iPortNo;
} AlarmOutPortPara, *pAlarmOutPortPara;

typedef struct tagAlarmInPortEnable
{
	int    iSize;
	int    iChannelNo;
	int    iPortNo;
	int    iEnable;//0-disenable;1-enable
}AlarmInPortEnable, *pAlarmInPortEnable;

typedef struct tagAlarmOutPortEnable
{
	int    iSize;
	int    iChannelNo;
	int    iPortNo;
	int    iEnable; //0-disenable;1-enable
}AlarmOutPortEnable, *pAlarmOutPortEnable;

typedef struct tagpAlarmInPortState
{
	int    iSize;
	int    iChannelNo;
	int    iPortNo;
	int    iState;//1-Alarm ;0-clear alarm    
	char   cAlarmTime[LEN_32]; //alarm time
}AlarmInPortState, *pAlarmInPortState;

typedef struct tagAlarmOutPortState
{
	int    iSize;
	int    iChannelNo;
	int    iPortNo;
	int    iState;//1-Alarm ;0-clear alarm       
}AlarmOutPortState, *pAlarmOutPortState;

typedef struct tagAlarmOutPortDelayTime
{
	int		iSize;
	int		iChannelNo;
	int		iPortNo;
	int		iClearType;			//0-Manual cancellation;1-Delay cancellation
	int		iDelayTime;			//clear alarm delay time
	int		iAlarmDelayTime;	//alarm delay time	0-5 second
}AlarmOutPortDelayTime, *pAlarmOutPortDelayTime;

typedef struct tagAlarmInPortPara
{
	int					iSize;
	int					iMode;		//0:normally open, 1:normally close
	int					iType;		//Peripheral Type 0: No Type (Alarm Input) 1: Pushbutton Alarm 2: Tipping Rain Gauge, 3: Coil Input
	float               fParam;    	//Accuracy of tipping bucket rain gauge	
	int					iChanNo;	//0x7fffffff Local param
	int					iPortNo;
} AlarmInPortPara, *pAlarmInPortPara;

#define INVALID_FLAG	0x7fffffff

//Take a picture with a picture search
typedef struct tagFaceSearchSnap
{
	int  			    iSize;			//structure size
	int					iChanCount;		//The number of channels to be searched
	int					iChanSize;		//The size of the structure QueryChanNo,sizeof(QueryChanNo)
	QueryChanNo*		pChanList;		//Channel list, structure QueryChanNo array variable
	NVS_FILE_TIME	    tBegTime;		//Search start time
	NVS_FILE_TIME	    tEndTime;		//Search end time
	char			    cPicturePath[LEN_256];	//The name of the picture to be passed in to search for a picture by picture. (Make sure the image exists locally and can be opened normally)
	int 				iSimilarity;	//Snapshot similarity by image search
	int 			    iSortMode;		//Sorting method: 0-sort by time, 1-sort by similarity(0-sort by time 1-sort by similarity)
	int                 iTaskId;		//The transaction ID of the cutout modeling, this value is returned by the cutout result
}FaceSearchSnap, *pFaceSearchSnap;

//Get the search progress and pass in the parameter structure
typedef struct tagFaceSearchSnapProcess
{
	int    iSize;						//structure size
	int	   iTaskId;						//The transaction ID of the cutout modeling, this value is returned by the cutout result
} FaceSearchSnapProcess, *pFaceSearchSnapProcess;

typedef struct tagFaceSearchSnapQuery
{
	int    iSize;			//structure size
	int    iTaskId;			//The transaction ID of the cutout modeling, this value is returned by the cutout result
	int    iPageSize;		//The page size of each query to capture the image by image search, it is recommended to record 20 records each time
	int    iPageNo;			//The page number of the query:0,1,2,3......
}FaceSearchSnapQuery, *pFaceSearchSnapQuery;

typedef struct tagFaceSearchSnapResult{
	int					iSize;				//structure size
	int					iChanNo;			//Channel number, the value range depends on the device type, 0x7FFFFFFF represents all channels
	int					iTotal;				//The total number of records found
	int					iCurPageCount;		//The number of this acquisition, the page size
	int					iItemIndex;			//Current page number, pass in the page number according to the page size. For example, there are a total of 100 records, 20 records are taken each time, and the page numbers are 0, 1, 2, 3, 4.
	NVS_FILE_TIME		tBegTime;			//record start time
	NVS_FILE_TIME		tEndTime;			//record end time
	int  				iAge;				//record age value
	int                 iSex;				//Recorded gender: 1-male, 2-female, 3-unknown
	int					iNation;			//Recorded ethnicity: 1-Han, 2-Minority
	int					iWearGlasses;		//Indicates wearing glasses: 0-reserved, 1-wearing, 2-not wearing
	int					iWearMask;			//Indicates wearing a mask: 0-reserved, 1-wearing, 2-not wearing
	int					iSimilarity;		//Indicates similarity, ranging from 0-100
	VcaFileAttr			tPicSnap;			//Snapshot Properties
	VcaFileAttr			tPicNeg;			//Face basemap properties
	char				cLibUUID[LEN_UUID];	//The ID of the face database on the platform
	char				cFaceUUID[LEN_UUID];//The picture corresponds to the ID on the platform
	char				cName[LEN_64];		//Name
}FaceSearchSnapResult, *pFaceSearchSnapResult;

#define TYPE_SNAP_AGRIBANK    20000
typedef struct tagSnapInfo
{
	int         iSize;
	int         iQValue;
	char        cLocalFileName[LEN_256];
}SnapInfo, *pSnapInfo;

typedef struct tagSnapInfoOut
{
	int         iSize;
	int         iQValue;
	char        cRemoteFileName[LEN_64];
}SnapInfoOut, *pSnapInfoOut;

#define MAX_PIC_TYPE_NUM   2
typedef struct tagPicStreamUploadParam
{
	int         iSize;			
	int         iSceneId;		//range:0~15
	int         iRuleNo;		//range:0~7
	int         iPicType;		//Picture type: 0-Background big picture, 1-Small picture
	int         iSnapEnable;	//Send enable:0-not upload, 1-upload
	int         iIsOsd;			//Overlay information: 0-not stack, 1-stack.When iPicType=1,this parameter is invalid.
	int         iQpvalue;		//Snap picture quality range:1-100
	int			iFaceFrameEnable;//Overlay face frame: 0-not stack, 1-stack.When iPicType=1,this parameter is invalid.
}PicStreamUploadParam, *pPicStreamUploadParam;

typedef struct tagITSLatestBkPlate
{
	long long lLicenseID;
	char      cLicense[LEN_32];
}ITSLatestBkPlate, *pITSLatestBkPlate;

typedef struct tagITSAlarmInfo
{
	NVS_FILE_TIME tTime;
	char          cLicense[LEN_32];
	char          cAddressName[LEN_128];
	char          cAreaName[LEN_128];
	char          cAlarmName[LEN_128];
}ITSAlarmInfo, *pITSAlarmInfo;

typedef struct tagHumanDetectArithmetic
{
	int				iSize;			
	int				iSceneID;			//Scene id(0~15)
	int				iRuleNo;			//0-7
	int				iSnapEnable;		//0-disenable,1-enabele
	int				iDisplayTarget;		//display target box, 0-not dispaly, 1-dispaly
	int				iMinSizeEx;			//minimum face size(0~10000 percentage of image width,10000 indicates the width of entire screen)
	int				iMaxSizeEx;			//maximum face size(0~10000 percentage of image width,10000 indicates the width of entire screen)
}HumanDetectArithmetic, *pHumanDetectArithmetic;

typedef struct tagSIPEncrypt
{
	int     iMode;
}SIPEncrypt,*pSIPEncrypt;

typedef struct tagSIPPublicKey
{
	char sPublicKey[LEN_256];
}SIPPublicKey,*pSIPPublicKey;

typedef struct __tagDormancyWork
{
	int iSize;
	int iBeginHour;
	int iBeginMinute;
	int iEndHour;
	int iEndMinute;
	int iWorkType;  //In bits,1-dormancy, 0-non-dormancy:Bit 0-white light, Bit 1-infrared light, Bit 2-laser, Bit 3-fan, Bit 4-speaker, Bit 5-wiper, Bit 6-motor H, Bit 7-motor V
    int iEnable;   //Whether Timing Sleep is Enabled: 0 Enabled, 1 Not Enabled
}TDormancyWork, *pTDormancyWork;

typedef struct __tagDormancyWorkV2
{
	int iSize;
	int iBeginHour;
	int iBeginMinute;
	int iBeginSecond;
	int iEndHour;
	int iEndMinute;
	int iEndSecond;
	int iWorkType;  //In bits,1-dormancy, 0-non-dormancy:Bit 0-white light, Bit 1-infrared light, Bit 2-laser, Bit 3-fan, Bit 4-speaker, Bit 5-wiper, Bit 6-motor H, Bit 7-motor V
	int iEnable;   //Whether Timing Sleep is Enabled: 0 Enabled, 1 Not Enabled
}TDormancyWorkV2, *pTDormancyWorkV2;

#define  MAX_DORMANCY_SCHEDULE 48
typedef struct __tagDormancySchedule
{	
	int iSize;
	int iWeekDay;  //Sunday - Saturday : 0-6
	TDormancyWork tWork[MAX_DORMANCY_SCHEDULE];
	int iDormancyType; //low power dormancy type
	int iSegmentNum;	//Period of time num
}TDormancySchedule, *pTDormancySchedule;

typedef struct __tagDormancyScheduleV2
{	
	int iSize;
	int iWeekDay;  //Sunday - Saturday : 0-6
	TDormancyWorkV2 tWorkV2[MAX_DORMANCY_SCHEDULE];
	int iDormancyType; //low power dormancy type
	int iSegmentNum;	//Period of time num
}TDormancyScheduleV2, *pTDormancyScheduleV2;

typedef struct __tagDormancyState
{
	int		iSize;
	int		iEnable;  //whether the device is in Dormancy state:In bits,1-dormancy, 0-non-dormancy:Bit 0-white light, Bit 1-infrared light, Bit 2-laser, Bit 3-fan, Bit 4-speaker, Bit 5-wiper, Bit 6-motor H, Bit 7-motor V
	int		iDormancyType;//0,:default,1:normal 2:low power 3 super low power 4 extreme low power
	char	cFactoryID[LEN_64];
	int     iActiveType;//0:non-active 1:active with reg 2:active without reg
	int		iWakeUpTime;
}TDormancyState, *pTDormancyState;

typedef struct __tagDormancyLowPowerParam
{
	int		iSize;
	int		iDormancyType;		//Low power sleep type 0:no sleep 1:low power sleep  2:Ultra-low power dormancy  3:Very low power  dormancy
	int		iRecoveryTime;		//range:1-7200s
	int		iPlanEnable;		//DormancyEnable 0:no use 1:Enable
	int		iPlanType;			//DormancyType  0:Period of time 1:timing
	int		iWakeUpType;		//deal by bit,bit0:mobile data bit1:phone bit2: text message
	int		iStartTime;			//When iplantype = 1, the sleep plan type is valid at fixed time, which indicates the start time of executing the fixed time plan
								//Bit24-bit31: when it is 1, it indicates that the timing start time is valid, and when it is 0, it is invalid
								//Bit16-bit23: start hour
								//Bit15-bit8: start minutes
}TDormancyLowPowerParam, *pTDormancyLowPowerParam;

typedef struct __tagDormancySetTime
{
	int		iSize;
	int	    iTime;
	int     iType;
	int     iEnable;
}TDormancySetTime, *pDormancySetTime;

typedef struct __tagDormancyTime
{
	int		iSize;
	int		iDormancyType;
	int		iTimeNum;
	TDormancySetTime tWork[MAX_TIMESLOTNUM];
}TDormancyTime, *pTDormancyTime;

typedef struct __tagNetReduceFlowCtrl
{
	int iSize;
	int iEnable;//Bit 0 - Information report, Bit1 - picture return; 0 - enabled, 1 - no enabled
}TNetReduceFlowCtrl, *pNetReduceFlowCtrl;

#define DEFAULT_STATE			0
#define NORMAL_STATE			1
#define NORMAL_LOW_POWER		2
#define SUPER_LOW_POWER			3
#define EXTREME_LOW_POWER		4

#define NO_ACTIVE			0
#define ACTIVE_WITHREG		1
#define ACTIVE_WITHOUTREG	2

typedef struct __tagDormancySet
{
	int iSize;
	int iEnable;//iDormancyType=1 Low power sleep: bitwise representation, 1-sleep, 0-no sleep, bit0-white light, bit1-infrared light, bit2-laser, bit3-fan, bit4-speaker, bit5-wiper, bit6-motor H, bit7- Motor V
				//iDormancyType=2 During ultra-low power sleep: 1-sleep, 0-wake up
				//iDormancyType=3 Very low power sleep: 1-sleep, 0-wake up
	int iResult;
	int iDormancyType;//Very low power consumption 0: reserved; 1: low power consumption; 2: ultra-low power consumption; 3; very low power consumption (if it is to wake up the device, 3 does not take effect) sleep: 1-sleep, 0-wake up
	int iActiveType;//Valid when iDormancyType = 2,3, 0: Inactive mode 1: Active mode with directory server 2: Active mode without directory server
	char cFactoryID[LEN_64];//Valid when iDormancyType = 2,3
}DormancySet, *pDormancySet;

#define FILTER_CONDITION_MAX_NUM    64		//max number of filter conditions
#define FILTER_CONDITION_LEN		16		//Length of a filter condition
typedef struct tagITSIllegalParkFilterPlate
{
	int  iSize;		
	int  iSceneId;		//Scene ID,0-15
	int  iAreaNo;		//Area No,0-7
	int  iEnable;		//License plate filtering enabled,0: not enable,1:enable
	int  iFilterNum;	//number of filter conditions
	char cFilterCondition[FILTER_CONDITION_MAX_NUM][FILTER_CONDITION_LEN]; //Filter field
}ITSIllegalParkFilterPlate, *pITSIllegalParkFilterPlate;

#define PARKCARNUM_MAX_LEN          32
typedef struct tagITSParkCarNum
{
	int  iSize;
	int  iChannel;
	char cCarNum[PARKCARNUM_MAX_LEN];
	int  iParkStatus;   //0:no changes; 1:start(first report); 2:end(car leaves or record finished).
}ITSParkCarNum, *pITSParkCarNum;

typedef struct __tagVirtualGaugeCalib
{
	int iSize;       
	int iChannel;		 
	int	iScene;	       //scene num:0-15
	int	iType;	       //0:base water point, 1:Ordinary point
	int	iNum;	       //iType=0,iNum=0;iType=1,iNum=0-30
	int	iPosX;	       //per ten thousand (0-10000)
	int	iPosY;	       //per ten thousand (0-10000)
	int iMarkPosX;     //range:0-10000
	int iMarkPosY;     //range:0-10000
	int iCalcCalibPos;	//Enable calculation of laser dot coordinates
	int iCalcMarkPos;	//Enable calculation of marker point coordinates 
}VirtualGaugeCalib, *pVirtualGaugeCalib;

#define MAX_VCA_PEPT_POINT_NUM			 8
typedef struct tagVCAPEPT
{
	VCARule				tRule;					//Rules General Parameters
	vca_TDisplayParam	tDisplayParam;			//Display The Parameter Settings
	int					iDisplayTarget;			//Display Target, 0-Not Dispaly, 1-Dispaly
	int					iMaxSize;				//Max Target Size(Reserved:Percentage of image width)
	int					iMinSize;				//Min Target Size(Reserved:Percentage of image width)
	int					iSensitivity;			//Sensitivity
	int					iModelType;				//bit0: Zone Invasion bit1: Exception residency
	int					iTargetType;			//Target Type,bit1:Car bit2:SUV bit3:Pickup truck bit4:Tanker bit5:Van van bit6:Big truck bit7:Forklift bit8:Excavator bit9:Engineering bit10:Two-wheeler bit11:Tricycle bit31:Other types
	int 				iTimeThreshold;			//Resident Alarm Time
	int					iPointNum;				//Polygon Area Vertex Number
	vca_TPoint     		stPoints[MAX_VCA_PEPT_POINT_NUM];	//Vertex Coordinates		
}VCAPEPT, *pVCAPEPT;

#define MAX_CHEFHATDETECT_POINT_NUM			8
typedef struct tagVCAChefHatDetect
{
	int					iSceneID;				//scene ID(0~31)
	int					iRuleID;				//rule ID(0~15)
	int					iSensitivity;			//Sensitivity 0~100
	int					iPushMode;				//0: Reserved, 1: fastest, 2: best
	int					iPointNum;				//Polygon Area Vertex Number
	vca_TPoint     	stPoints[MAX_CHEFHATDETECT_POINT_NUM]; //Vertex Coordinates		
}VCAChefHatDetect, *pVCAChefHatDetect;

#define MAX_CHEFMASKDETECT_POINT_NUM		8
typedef struct tagVCAChefMaskDetect
{
	int					iSceneID;				//scene ID(0~31)
	int					iRuleID;				//rule ID(0~15)
	int					iSensitivity;			//Sensitivity 0~100
	int					iPushMode;				//0: Reserved, 1: fastest, 2: best
	int					iPointNum;				//Polygon Area point Number
	vca_TPoint     	stPoints[MAX_CHEFMASKDETECT_POINT_NUM]; //Vertex Coordinates		
}VCAChefMaskDetect, *pVCAChefMaskDetect;

#define CHEFDETECT_TYPE_CLOTHES			0	//chef's clothes
#define MAX_CHEFDETECT_TYPE				1	//max chef detect type
#define CHEFDETECT_PUSHPICMODE_RESERVE	0	//push graph strategy reserve
#define CHEFDETECT_PUSHPICMODE_FAST		1	//push graph strategy fast
#define CHEFDETECT_PUSHPICMODE_BEST		2	//push graph strategy best
#define MAX_CHEFDETECT_POINT_COUNT		8	//max number of vertices in polygon area 
typedef struct tagVCAChefDetect
{
	int					iType;					//input para:0: to detect chef's clothes
	int					iSceneID;				//input para:scene ID(0~31)
	int					iRuleID;				//input para:rule ID(0~15)
	int					iSensitivity;			//Sensitivity 0~100
	int					iPushMode;				//0: Reserved, 1: fastest, 2: best
	int					iPointCount;			//Polygon Area point count
	vca_TPoint     		tPoints[MAX_CHEFDETECT_POINT_COUNT]; //Vertex Coordinates		
} VCAChefDetect, *pVCAChefDetect;

typedef struct tagVCASenceSnap
{
	int		iSnapEnable;						//Scene Snap,  1-enable 0-not enable
}VCASenceSnap, *pVCASenceSnap;

typedef struct __tagVirtualGaugeCalibResult
{
	int iSize;
	int iChannel;		
	int	iScene;	       //scene num:0-15
	int	iType;	       //0:base water point, 1:Ordinary point
	int	iNum;	       //iType=0,iNum=0;iType=1,iNum=0-30
	int	iPosX;	       //per ten thousand (0-10000)
	int	iPosY;	       //per ten thousand (0-10000)
	int iMarkPosX;     //range: 0-10000
	int iMarkPosY;     //range: 0-10000
	int iDistance;
	int iAltitude;     //RTK data
	int iTiltAngle;    //Angle
	int iWaterLevel;   //Water Level,iType = 0  valid
	int iRiverWidth;   //the River of Width iType = 0  valid
	int iResult;       //Calib Result,0:success, -1:failed
	int iCalcCalibPos;	//Enable calculation of laser dot coordinates
	int iCalcMarkPos;	//Enable calculation of marker point coordinates 
}VirtualGaugeCalibResult, *pVirtualGaugeCalibResult;


typedef struct __tagVirtualGaugeParam
{
	int  iSize;
	int  iScene;            //scene num:0-15
	int  iType;             //0:base water point, 1:Ordinary point
	int  iSum;              //total num
	int  iNum;              
	int  iPosX;             //per ten thousand (0-10000)
	int  iPosY;             //per ten thousand (0-10000)
	int  iMarkPosX;         //range:0-10000
	int  iMarkPosY;         //range:0-10000
	int  iDistance;
	int  iAltitude;         //RTK data
	int  iTitleAngle;        //Angle
	int  iWaterLevel;       //Water Level,iType = 0  valid
	int	 iCalibType;		//Laser dot coordinate type
	int	 iMarkType;			//Mark point coordinate type
}VirtualGaugeParam, *pVirtualGaugeParam;


typedef struct __tagUploadStateInfo
{
	int      iSize;
	int      iStation;
}UploadStateInfo, *pUploadStateInfo;

typedef struct __tagSetQueryFlow
{
	int               iSize;
	int               iChn;
	int               iPageNo;        //page num
	int               iPageSize;      //info num in every page
    NVS_FILE_TIME     tStartTime;     //query from time
	NVS_FILE_TIME     tEndTime;       //query end time
}SetQueryFlow, *pSetQueryFlow;

typedef struct __tagSetQueryFlowEmbed
{
	int               iSize;
	int               iChn;
	int               iPageNo;
	int               iPageSize;
	int               iStartTime;
	int               iEndTime;
}SetQueryFlowEmbed, *pSetQueryFlowEmbed;

typedef struct __tagQueryFlowInfo
{
	int                iSize;
	int                iTotal;	       //total info num
	int  	           iPageNo;	       //current page no
	int                iPageSize;	       //current info num in current page
	int    	           iIndex;           //info index
	int                iPlace;           //Station number
	int                iScene;           //Scene num
	unsigned int       iGroup;           
	NVS_FILE_TIME      tRecordTime;     //Record time
	int                iWaterSpeed;	   //Water Speed
	int                iWaterLevel;	   //Water Level
	int                iDistance;	
	int                iSource;			//0 Algorithm Get; 1 Peripheral Get
	int                iRuleID;			//0~7
	int		           iDetectNum;        //Detection points  1~30
	int                iCurrentNum;		//Current nod number
	NVS_FILE_TIME      tStartTime;     //Video start time
}QueryFlowInfo, *pQueryFlowInfo;

typedef struct __tagQueryFlowInfoEmbed
{
	int                iSize;
	int                iTotal;	       //total info num
	int  	           iPageNo;	       //current page no
	int                iPageSize;	       //current info num in current page
	int    	           iIndex;           //info index
	int                iPlace;           //Station number
	int                iScene;           //Scene num
	unsigned int       iGroup;           
	int                iRecordTime;     //Record time
	int                iWaterSpeed;	   //Water Speed
	int                iWaterLevel;	   //Water Level
	int                iDistance;	
	int                iSource;			//0 Algorithm Get; 1 Peripheral Get
	int                iRuleID;			//0~7
	int		           iDetectNum;        //Detection points  1~30
	int                iCurrentNum;		//Current nod number
	int                iStartTime;     //Video start time
}QueryFlowInfoEmbed, *pQueryFlowInfoEmbed;

typedef struct __tagAutoJust
{
	int					iSize;
	int					iChanNo; //channel no
	int                 iFieldOfVision;	//0-reserved 1-big 2-small
}AutoJust, *pAutoJust;

typedef struct __tagSceneHeight
{
	int                 iSize;
	int                 iChannel;
	int					iAutoZoom;// Auto adjust frame rate 0-reserved,1-open,2-close
}SceneHeight, *pSceneHeight;

typedef struct __tagSceneHeightResult
{
	int                 iSize;
	int                 iChannel;
	int                 iResult;
}SceneHeightResult, *pSceneHeightResult;

typedef struct _tagSinglePic
{
	int                 iSize;
	int                 iVoDevId; //1-VGA/HDMI0, 17-HDMI1(bt1120), 33-CVBS,49-VC,50-VC1 (H264)  ,Default:VC
	int                 iAct;     //1:Entry SinglePic 2:Exit SinglePic
}SinglePic, *pSinglePic;



typedef struct tagGpsCoordinate
{
	int				iDirection;
	int				iDegree;
	int				iMinute;
	int				iSecond;
}GpsCoordinate, *pGpsCoordinate;

typedef struct tagGpsPointInfo
{
	GpsCoordinate		tLongitudeInfo;	//Longitude iDirection:(0-e, 1-w), degrees (0-180), minutes (0-59), seconds (0-59.99*100)
	GpsCoordinate		tLatitudeInfo;	//Latitude iDirection:(0-s, 1-n), degrees (0-180), minutes (0-59), seconds (0-59.99*100)
}GpsPointInfo, *pGpsPointInfo;

#define MAX_GPS_AREA_NUM			 128
#define MAX_GPS_POINT_NUM			 8
typedef struct tagGpsDangerArea
{
	int					iSize;
	int					iChanNo;	//channel no
	int					iAreaId;	//Area Id,range:0-127
	int					iPointNum;	//Number of vertices in the region,0 indicates the removal of the area.
	GpsPointInfo		tPointInfo[MAX_GPS_POINT_NUM];	//Point coordinates
}GpsDangerArea, *pGpsDangerArea;

#define MAX_POLYGON_POINT_NUM		 16
typedef struct tagNavigationShipDetection
{
	int					iSize;
	int					iChanNo;		//channel no
	int					iSceneId;		//range:0~31
	int					iRuleNo;		//range:0~15
	int					iSensitiv;		//sensitive:range:0~100
	int					iPointNum;		//Number of vertices in a polygon area,rang:3~8
	TPoint				tPoint[MAX_POLYGON_POINT_NUM];	//Point coordinates
}NavigationShipDetection, *pNavigationShipDetection;

typedef struct tagLocate3DPrediction
{
	int					iSize;
	int					iChanNo;		//channel no
	int					iTime;			//Prediction time: unit/s 1-30s
	int					iMultiple;		//Area magnification 1-5
}Locate3DPrediction, *pLocate3DPrediction;



#define MAX_CRUISE_ADD_COUNT  2
#define MAX_AREA_TYPE    2
#define SET_AREA         1
#define CALL_AREA        2
#define DELETE_AREA      3
typedef struct __tagDetectAreaPoseX
{
	int                 iSize;
	int                 iSceneId;  //Scene Num:0-15
	int                 iCruiseAddMode; // 0:Auto;1:Manual
	int                 iAreaNum;  //0-127
	int                 iOperationType;//1-Set Area 2-Call Area 3-Detect Area
	int                 iAreaType;//0-flow rate 1-water level water gauge
}DetectAreaPoseX, *pDetectAreaPoseX;

typedef struct __tagDetectAreaPoseXResult
{
	int                 iSize;
	int                 iResult;  //0:success, 1:fail
	int                 iSceneID;
	int                 iCruiseAddMode; //0:Auto;1:Manual
	int                 iOperationType;////1-Set Area 2-Call Area 3-Detect Area
	int                 iAreaNum;//0-127
    int                 iPtzP;
	int                 iPtzT;
	int                 iPtzZ;
	int                 iResultInfo;	//If the iresult field is not 0, it is valid to indicate the error information of the corresponding error code; if iresult = 3, it is the current diagonal distance in meters
    int                 iAreaType;//0-flow rate 1-water level dipstick 2-zero preset position
	int                 iAngleValue;//Inclinometer angle x10000, unit is degree, range 0-360
}DetectAreaPoseXResult, *pDetectAreaPoseXResult;

typedef struct __tagDetectAreaParaX
{
	int                 iSize;
	int                 iSceneId;  //Scene Num:0-15
	int                 iCruiseAddMode; //0:Auto;1:Manual
	int                 iAreaNum;  //0-127
	int                 iState;//0:unset, 1;set
	int                 iPtzP;
	int                 iPtzT;
	int                 iPtzZ;
	int                 iAreaType;//0-flow rate 1-water level dipstick 2-zero preset position
	int                 iAngleValue;//Inclinometer angle x10000, unit is degree, range 0-360
}DetectAreaParaX, *pDetectAreaParaX;

typedef struct tagCallParamResult
{
	int		iBufSize;					//Call gengeral parameters structure size
	int		iType;						//0-Call Scene ID; 1-Call privacy shelter location 2- call vca scene 3 - enable intelligent scene quickly 4-quickly start warning scene, 5-fire detection shielding area, 6-smoke detection shielding area, 7-temperature difference detection shielding area
	int		iValue;						//Scene ID range:0~15;  privacy shelter location range:0~23
	int		iSceneType;					//0-vca 1-alert
	int     iResult;                    //0:success;other:failed
}CallParamResult, *pCallParamResult;

typedef struct tagHolidayScheTime
{
	int     iSize;
	int     iStartHour;
	int     iStartMin;
	int     iEndHour;
	int     iEndMin;
}HolidayScheTime, *pHolidayScheTime;

#define MAX_HOLIDAY_PLAN_ID   8
#define MAX_HOLIDAY_PARAM_ID  32
typedef struct tagHolidaySche
{
	int               iSize;
	int               iPlanID; //planid:0-7
	int               iEnable; //0:not set Sche, 1:SetSchedule
	char              pcPlanName[LEN_32];
	HolidayScheTime   tScheDule;
}HolidaySche, *pHolidaySche;

typedef struct tagSetPlanByDate
{
	int              iYear;
	int              iMonth;
	int              iDay;
}SetPlanByDate, *pSetPlanByDate;

typedef struct tagSetPlanByWeek
{
	int              iMonthofYear;
	int              iWeekofMonth;
	int              iDayofWeek;
}SetPlanByWeek, *pSetPlanByWeek;

typedef struct tagSetPlanByMonth
{
	int            iMonth;
	int            iDay;
}SetPlanByMonth, *pSetPlanByMonth;

typedef union tagPlanTime
{
	SetPlanByDate   tSetByDate;
	SetPlanByWeek   tSetByWeek;
    SetPlanByMonth  tSetByMonth;
	int             iCommonInt[LEN_4];
}PlanTime, *pPlanTime;

#define SET_HOLIDAY_BYDATE    0
#define SET_HOLIDAY_BYWEEK    1
#define SET_HOLIDAY_BYMONTH   2
#define SET_MAX_HOLIDAY_MODE  3
typedef struct tagHolidayPlan
{
	int               iSize;
	int               iHolidayID;
	int               iEnable;
	int               iPlanID;
	int               iSetMode;   ////Time format,0:By date (year month day) 1:By week(month  week) 2:By month(Month day)
	char              pcHolidayName[LEN_32];
	PlanTime          tStartTime;
	PlanTime          tStopTime;
}HolidayPlan, *pHolidayPlan;

typedef struct tagTrafficFlowQuery
{
	int            iSize;
	int            iChn;
	int            iPageNo;
	int            iPageSize;
	NVS_FILE_TIME  tStartTime;
	NVS_FILE_TIME  tEndTime;
}TrafficFlowQuery, *pTrafficFlowQuery;

typedef struct tagCarTypeNum
{
	int            iSize;
	int            iCarType;
	int            iCarNum;
}CarTypeNum, *pCarTypeNum;

typedef struct tagTrafficFlowInfo
{
	int            iSize;
	int            iChn;           //chn Number
	int            iTotalNum;      //total info numbers
	int            iPageNo;        //current page No
	int            iPageSize;      //info numbers in this pageNo
	int            iIndex;         //info No
	int            iLaneNo;        //0-5
	char           pcRoadName[LEN_64]; 
	NVS_FILE_TIME  tStartTime;
	NVS_FILE_TIME  tEndTime;
	int            iFlow;
	int            iHoldRate;      //percent
	int            iSpeed;         //Km/h
	int            iDistance;      //Second
	int            iCarTypeTotal;  
	CarTypeNum     tCarTypeNum[LEN_32];//carType1:num1,......carTypen:numN
	int            iCarQueueLength;         //mm
	int            iHeadDistance;           //mm
	int            iRoomRate;               //Spacing percent
	int            iRunState;               //state:0:Unknown 1:stop 2:slow 3:No car 4:fluent
	int            iSceneID;       //0~31
}TrafficFlowInfo, *pTrafficFlowInfo;

typedef struct tagTencentInfo
{
	int   iSize;
	char  pcURL[LEN_64];         //url address
	char  pcID[LEN_64];          //ID
	char  pcKey[LEN_64];
}TencentInfo, *pTencentInfo;

#define MAX_POLYGON_AREA_POINT_NUM		 8
typedef struct tagGranaryVehicleDetect
{
	int					iSize;
	int					iChanNo;		//channel no
	int					iSceneId;		//range:0~31
	int					iRuleNo;		//range:0~15
	int					iSensitiv;		//sensitive:range:0~100
	int					iPointNum;		//Number of vertices in a polygon area,rang:3~8
	TPoint				tPoint[MAX_POLYGON_AREA_POINT_NUM];	//Point coordinates
}GranaryVehicleDetect, *pGranaryVehicleDetect;

typedef struct tagGranaryVehicleDelay
{
	int					iSize;
	int					iChanNo;		//channel no
	int					iTime;			//unit:s 3D positioning operation is carried out after the vehicle's stationary time reaches the set time
	int					iPreset;		//Preset num
}GranaryVehicleDelay, *pGranaryVehicleDelay;

typedef struct tagModifyFrontPsd
{
	int           iSize;
	char          pcUserName[LEN_16];
	char          pcOldPassword[LEN_16];
	char          pcNewPassword[LEN_16];
}ModifyFrontPsd, *pModifyFrontPsd;

#define MAX_VCA_STRANDED_POINT_NUM			 10
typedef struct tagVCAStranded
{
	int					iDevType;				//0-IPC,1-NVR
	VCARule				tRule;					//Rules General Parameters
	vca_TDisplayParam	tDisplayParam;			//Display The Parameter Settings
	int					iDisplayTarget;			//Display Target, 0-Not Dispaly, 1-Dispaly
	int					iMaxSize;				//Max Target Size(Reserved:Percentage of image width)
	int					iMinSize;				//Min Target Size(Reserved:Percentage of image width)
	int					iSensitivity;			//Sensitivity
	int					iAlarmTime;				//Alarm Time
	int					iPointNum;				//Polygon Area Vertex Number
	vca_TPoint     		stPoints[MAX_VCA_STRANDED_POINT_NUM];	//Vertex Coordinates		
}VCAStranded, *pVCAStranded;

typedef struct tagVCAAlone
{
	VCACommonPara		tVCACommonPara;
	int					iAlarmTime;				//Alarm Time	
}VCAAlone, *pVCAAlone;

#define MAX_VCA_DELIVERGOODS_POINT_NUM			 10
typedef struct tagVCADeliverGoods
{
	int					iDevType;				//0-IPC,1-NVR
	VCARule				tRule;					//Rules General Parameters
	vca_TDisplayParam	tDisplayParam;			//Display The Parameter Settings
	int					iDisplayTarget;			//Display Target, 0-Not Dispaly, 1-Dispaly
	int					iMaxSize;				//Max Target Size(Reserved:Percentage of image width)
	int					iMinSize;				//Min Target Size(Reserved:Percentage of image width)
	int					iSensitivity;			//Sensitivity
	int					iPointNum;				//Polygon Area Vertex Number
	vca_TPoint     		stPoints[MAX_VCA_DELIVERGOODS_POINT_NUM];	//Vertex Coordinates		
}VCADeliverGoods, *pVCADeliverGoods;

typedef struct tagVCATops
{
	int					iChanNo;
	int					iDevType;				//0-IPC,1-NVR
	int					iSceneID;				//
	int					iVcaType;
	int					iTops;					//Reference value of calculation force occupied by this algorithm, range 1-100
	int					iMaxCnt;				//The maximum number of this algorithm to open, range 1-100
	int					iUsedCnt;				//The number of this algorithm has been opened, range 0-100
}VCATops, *pVCATops;


typedef struct tagShdbRunState
{
	int					iSize;
	int					iRunState;				//Running state, 0: not running; 1: running 
}ShdbRunState, *pShdbRunState;


#define MAX_SHDB_CHAN_NUM   1024 
typedef struct tagShdbAlarmPic
{
	int					iSize;
	int					iEnable;				//Alarm linkage enable, 0: not enable; 1: Enable 
	int					iPreTm;					//Pre shooting time, settable: 0, 1, 2, 3, 4, 5, 10, 20, 30, 40, 50, 60s 
	int					iDelayTm;				//Delay time, settable: 0, 1, 2, 3, 4, 5, 10, 20, 30, 40, 50, 60s 
	int					iIntervalTm;			//Time interval, settable: 3,4,5,10,20,30,40,50,60s 
	int					iChanCount;				//channel number
	int					iChanList[MAX_SHDB_CHAN_NUM];
}ShdbAlarmPic, *pShdbAlarmPic;


#define MAX_SHDB_TIMESNAPGROUPS_NUM   4
#define CUR_SHDB_TIMESNAPGROUP_NUM    2
typedef struct tagShdbTimeSnapGroups
{
	int					iTmEnable;				//Point in time enable, 0: not enable, 1: Enable 
	int					iPicCnt;				//Capture times, temporarily fixed to 1 
	int					iBeginTm;				//Start time unit s 
	int					iEndTm;					//End time in seconds 
	int					iChanCount;				//channel number
	int					iChanList[MAX_SHDB_CHAN_NUM];
}ShdbTimeSnapGroups, *pShdbTimeSnapGroups;

typedef struct tagShdbTimeSnap
{
	int					iSize;
	int					iEnable;								//Daily Photo enabled, 0: not enabled; 1: enabled 
	int					iTmSnapGrpNum;							//Number of time point capture groups, maximum 4 groups, currently only 2 groups are open 
	ShdbTimeSnapGroups  tParam[MAX_SHDB_TIMESNAPGROUPS_NUM];	//Time point capture group number structure 
}ShdbTimeSnap, *pShdbTimeSnap;



typedef struct tagQueryShdbApprepairSys
{
	int					iSize;
	int					iRepairName;		    //Name of repair reporting system, 0: building intercom; 1: perimeter alarm; 2: networking alarm; 3: local alarm; 4: video security; 5: access control; 6: electronic patrol system; 7: other security systems; 
	int					iRepairType;		    //Repair type: 0: front end; 1: terminal; 2: system;
}QueryShdbApprepairSys, *pQueryShdbApprepairSys;

typedef struct tagShdbApprepairSysResult
{
	int					iSize;
	int					iRepairName;		   //Name of repair reporting system, 0: building intercom; 1: perimeter alarm; 2: networking alarm; 3: local alarm; 4: video security; 5: access control; 6: electronic patrol system; 7: other security systems; 
	int					iRepairType;           //Repair type: 0: front end; 1: terminal; 2: system;
	int					iResult;               //Execution result, 0: success; - 1: failure 
}ShdbApprepairSysResult, *pShdbApprepairSysResult;



typedef struct tagQueryShdbServiceType 
{
	int					iSize;
	int					iMaintainType;		  //Maintenance type, 0: normal; 1: exception repaired; 2: exception not repaired; 3: not selected 
	int					iRepairType;          //Repair type, 0: normal; 1: abnormal repaired; 2: abnormal not repaired; 3: not selected 
}QueryShdbServiceType, *pQueryShdbServiceType;

typedef struct tagShdbServiceTypeResult
{
	int					iSize;
	int					iMaintainType;		 //Maintenance type, 0: normal; 1: exception repaired; 2: exception not repaired; 3: not selected 
	int					iRepairType;		 //Repair type, 0: normal; 1: abnormal repaired; 2: abnormal not repaired; 3: not selected 
	int					iResult;			 //Execution result, 0: success; - 1: failure 
}ShdbServiceTypeResult, *pShdbServiceTypeResult;



typedef struct tagQueryShdbTestMainTain
{
	int					iSize;
	int					iOperType;			 //Operation type: 0: upload test picture; 1: upload maintenance picture
	int					iChanCount;			 //channel number
	int					iChanSize;			 //struct ChannelList size
	ChannelList*		pChanList;			 //channel list
}QueryShdbTestMainTain, *pQueryShdbTestMainTain;

typedef struct tagShdbTestMainTainResult
{
	int					iSize;
	int					iOperType;			 //Operation type: 0: upload test picture; 1: upload maintenance picture
	int					iChanCount;          //channel number
	int					iChanSize;			 //struct QueryChanNo size
	ChannelList*		pChanList;			 //channel list
	int					iResult;			 //Execution result, 0: success; - 1: failure
}ShdbTestMainTainResult, *pShdbTestMainTainResult;


#define  MAX_SHDB_POLICELD_NUM    32
#define  MAX_SHDB_PASSWD_NUM      32


typedef struct tagQueryShdbCheckManage
{
	int					iSize;
	char				cPoliceId[MAX_SHDB_POLICELD_NUM];	//Officer, 32 Max 
	char				cPasswd[MAX_SHDB_PASSWD_NUM];		//Password, up to 32 bits 
	int					iChanCount;							//channel number
	int					iChanSize;							//struct ChannelList size
	ChannelList*		pChanList;							//channel list
}QueryShdbCheckManage, *pQueryShdbCheckManage;

typedef struct tagShdbCheckManageResult
{
	int					iSize;
	char				cPoliceId[MAX_SHDB_POLICELD_NUM];   //Officer, 32 Max 
	char				cPasswd[MAX_SHDB_PASSWD_NUM];		//Password, up to 32 bits 
	int					iChanCount;							//channel number
	int					iChanSize;							//struct ChannelList size
	ChannelList*		pChanList;							//channel list
	int					iResult;							//Execution result, 0: success; - 1: failure
}ShdbCheckManageResult, *pShdbCheckManageResult;

typedef struct tagHsjjFocusstate
{
	int						iSize;
	int						iRunState;							//0: not focused; 1: focused
}HsjjFocusstate, *pHsjjFocusstate;

typedef struct tagAlmLoopDetec
{
	int                 iSize;        
	int                 iChannelNo;                   //channel number,0~N-1:ipc parameters of corresponding IPC channel;  
	                                                  //0x7fffffff:NVR local parameters
	int                 iPortNo;                      //port number
	int                 iEnable;                      //whether to open:0, close; 1, open
} AlmLoopDetec, *pAlmLoopDetec;

typedef struct tagIdentificationType
{
	int                 iSize;
	int                 iChannelNo;                    //channel number,0~N-1:ipc parameters of corresponding IPC channel; 
	                                                   //0x7fffffff:NVR local parameters
	int                 iProtocol;		               //protocol type, 0:rtsp,1:http
	int                 ibasicConfig;	               //basic auth config, 0:forbid ,1:allow
	int                 iDigestlConfig;                //digest authentication configuration,  0:forbid ,1:allow
	int					iAbstractAlgorithm;			   //Digest algorithm; when iProtocol=0 or 1, valid 0 means no such function, 1 means MD5, 2 means SHA256, 3 means MD5/SHA256
	int					iWSSEConfig;				   //WSSE authentication configuration "iProtocol=2, valid 0: forbidden, 1: allowed"
}IdentificationType, *pIdentificationType;

typedef struct tagDevAutoTimingParam
{
	int					iSize;
	int					iType;				//Timing type, 0-never, 1-year cycle, 2-month cycle, 3-week, 4-day 
	int					iWeekDay;			//Starting time: 1-7 from Monday to Sunday, valid when itype is 3 
	int					iMonth;				//Month, value range is 1-12, valid when itype = 1 
	int					iDay;				//Day, value range is 1-31, valid when itype = 1,2
	int					iHour; 				//Hour,value range is 0-23,valid When itype = 1,2,3,4
	int					iMinute;			//Minute,value range is 0-23,valid When itype = 1,2,3,4
	int					iSecond;			//Second,value range is 0-23,valid When itype = 1,2,3,4
}DevAutoTimingParam, *pDevAutoTimingParam;

typedef struct __tagIpFilter
{
	int iSize;
	char cIp[LENGTH_IPV4];
	char cSubMask[LENGTH_SUB_MASK];
	int iFilterType;								//Filter typr:0,Disable IP permission qualification;1,IP access is disabled;2,Allow IP access
	int iIpNum;										//Filter IP number,the maximum support 16 different IP addresses
	char cFilterIp[MAX_IP_FILTER_NUM][LENGTH_IPV4];	//Network address string, such as:pcFilterIp[0]= "192.168.1.10" 
}TIpFilter, * pTIpFilter;

typedef struct __tagIpv6Filter
{
	int iSize;
	int iIpNum;												//Filter IP number,the maximum support 16 different IP addresses
	int iFilterType;										//Filter typr:0,Disable IP permission qualification;1,IP access is disabled;2,Allow IP access
	char pcFilterIp[MAX_IP_FILTER_NUM][LENGTH_IPV6_V1];		//Network address string, such as:pcFilterIp[0]= "1234:5678:9abc:def::1" 
}TIpv6Filter, * pTIpv6Filter;

typedef struct tagIpv6FilterParam
{
	int					iSize;				
	int					iFilterType;														//Filter type (0-disable IP permission setting, 1-forbid IP access, 2-allow IP access)
	int					iIpNum;																//Filter ip number (iIpNum supports up to 48 different IP addresses)
	int					iPackageNum;														//total number of packages
	int					iListIndex;															//List number (starting from 1)
	int					iParamNum;															//Parameter list length (number of lists sent each time)
	char				pcFilterIp[MAX_IPV6_PACKAGE_FILTER_NUM][LENGTH_IPV6_V1];			//IPv6 address (network address string. For example: pcFilterIp1="1234:5678:9abc:def::1" or "192.168.1.10" (maximum length is 64 bytes))
}Ipv6FilterParam, * pIpv6FilterParam;

typedef struct tagCloudAutoDetect
{
	int					iSize;
	int					iChannelNo;				//Channel number, 1-NVR when upgrading ipc channel number starts from 0, 2-NVR cloud upgrade channel number is 0x7FFFFFFF
	int					iNewVerStat;			//is there a new version, 0-no new version, 1-new version
	char				cNewVer[LEN_64];		//new version, 64 bytes
	char				cReleaseData[LEN_32];	//Release time, 32 bytes, YYYY-MM-DD
}CloudAutoDetect, *pCloudAutoDetect;

typedef struct tagDeviceName
{
	int                 iSize;
	int                 iChannelNo;              //channel number,0~N-1:ipc parameters of corresponding IPC channel; 
	                                             //0x7fffffff:NVR local parameters
	char                pcDeviceName[LEN_32];    //device name
}DeviceName, *pDeviceName;

typedef struct tagChnDevInfo
{
	int					iSize;
	int					iChannelNo;					// output para,Channel number, iChannelNo according to the actual situation to determine iChannelNo= 0~n-1
	char				cMac[LEN_64];				// output para,Mac address, no more than 64 bytes
	char				cFactoryID[LEN_64];			// output para,Factory ID, no more than 64 bytes
	char				cBarCode[LEN_64];			// output para,Bar code, no more than 64 bytes
}ChnDevInfo, *pChnDevInfo;

typedef struct tagDomainParsePara
{
	int				iSize;
	char			cUserID[LEN_16];							//username
	char			cPassWord[LEN_16];							//password
	char			cHostName[LEN_32];							//device name
	int				iInterval;									//Registration interval
	char			cDomain1[LEN_32];							//Server 1 domain name
	char			cDomain2[LEN_32];							//Server 2 domain name
	int				iPort1;										//Server port 1
	int				iPort2;										//Server port 2
	char			cDomain1v6[LENGTH_IPV6_V1];					//Server 1 domain name
	char			cDomain2v6[LENGTH_IPV6_V1];					//Server 2 domain name
}DomainParsePara, *pDomainParsePara;

typedef struct	tagNVS_NFS_DEVEx
{
	int		iSize;
	char	cDeviceIP[LEN_16];					//NFS IP
	char	cStorePath[LEN_250];				//NFS Path
	char	cUsername[LEN_16];					//User Name
	char	cPassword[LEN_16];					//Password
	int		iState;								
	char	cDeviceIPv6[LENGTH_IPV6_V1];		//IPv6
}NVS_NFS_DEVEx,*pNVS_NFS_DEVEx;

typedef struct tagWaterLevelSource
{
	int				iSize;				//input para: Structure waterlevelsource size 
	int				iChannelNo;			//input para: Channel number 
	int				iType;				//input para: Water level data source type, 0-reserved; 1-manual setting; 2-network access; 3-peripheral access,4-water level algorithm acquisition
	int				iValue;				//input para: Water level in mm, valid when itype = 1 	
}WaterLevelSource, *pWaterLevelSource;

typedef struct tagWaterLevelSourceID
{
	int				iSize;				//input para: Structure waterlevelsourceid size 
	int				iChannelNo;			//input para: Channel number 
	char			cFactoryID[LEN_64];	//input para: Factory id, no more than 64 bytes 
}WaterLevelSourceID, *pWaterLevelSourceID;


#define IPV6_ADDRLIST_NUM_MAX				16

#define IPV6_ADDRESS_MANUAL_MODE				1	//MANUAL
#define IPV6_ADDRESS_DHCP_MODE					2	//DHCP
#define IPV6_ADDRESS_ANNOUNCEMENT_MODE			3	//Routing announcement mode
#define IPV6_ADDRESS_MODE_MAX					4	//Mode max num

typedef struct tagIPV6AddrAndPrefix
{
	char			cIP[LENGTH_IPV6_V1];	
	int				iPrefixLen;			
}IPV6AddrAndPrefix, *pIPV6AddrAndPrefix;

typedef struct tagIPV6AddrList
{
	int					iSize;									//input para: Structure waterlevelsourceid size 
	int					iChannelNo;								//input para: Channel number 
	int					iLanNo;									//input para: Lan number 0-MAX_LAN_NUM
	int					iIPMode;								//input para: 1-MANUAL mode 2-DHCP mode ,3-Routing announcement mode
	int					iIPListNum;								//output para: IP num
	IPV6AddrAndPrefix	tIPInfo[IPV6_ADDRLIST_NUM_MAX];			//ooutput para: IP address list
}IPV6AddrList, *pIPV6AddrList;


#define MAX_SMOKEDETECT_POINT_NUM			8
typedef struct tagVCASmokeDetect
{
	int					iSceneID;						     //scene ID(0~31)
	int					iRuleID;						     //rule ID(0~15)
	int                 iValid;					             //0;invalid; 1:valid(default:0)
	int					iSensitivity;					     //Sensitivity 0~100
	int					iPointNum;						     //Polygon Area point Number
	vca_TPoint     	    stPoints[MAX_SMOKEDETECT_POINT_NUM]; //Vertex Coordinates		
}VCASmokeDetect, *pVCASmokeDetect;

#define MAX_PHONEDETECT_POINT_NUM		8
typedef struct tagVCAPhoneDetect
{
	int					iSceneID;						     //scene ID(0~31)
	int					iRuleID;						     //rule ID(0~15)
	int                 iValid;					             //0;invalid; 1:valid(default:0)
	int					iSensitivity;					     //Sensitivity 0~100
	int					iPointNum;						     //Polygon Area point Number
	vca_TPoint     	    stPoints[MAX_PHONEDETECT_POINT_NUM]; //Vertex Coordinates		
}VCAPhoneDetect, *pVCAPhoneDetect;

#define MAX_SLUICEGATE_CEIL_COUNT	10	//MAX_VCA_SLUICEGATE_COUNT*2

typedef struct tagCeilLineInfo
{	
	vca_TPoint			tPointStart;			
	vca_TPoint			tPointEnd;	
}CeilLineInfo, *pCeilLineInfo;

typedef struct tagVcaSluiceGateCeil
{
	int					iSize;										//input para:Structure size
	VCARule				tRule;										//input para
	int					iCeilLineCount;								//input para:Ceil line count
	CeilLineInfo		tCeilLineInfo[MAX_SLUICEGATE_CEIL_COUNT];	//output para:Ceil line point info
}VcaSluiceGateCeil, *pVcaSluiceGateCeil;

typedef struct tagOsdClarity
{
	int				iSize;								// input para Structure size
	int				iOsdType;							// input para Character type, 0: channel name 1: Date Time 2: additional character 1 3: additional character 2 4: additional character 3 5: additional character 4 6: additional character 5 
	int				iBClarity;							// input para Background transparency, 0-100, smaller, more transparent 
	int				iFClarity;							// input para Foreground transparency, 0-100, smaller, more transparent 
}OsdClarity, *pOsdClarity;

typedef struct tagLedPowerLimit
{
	int				iSize;							// output para Structure size
	int				iNearLEDPower;					// output para The power consumption per unit brightness of the approach lamp is increased by 1000 times. For example, when the power consumption is 0.05W, the value of this field is 50, the same below 
	int				iFarLEDPower;					// output para The power consumption per unit brightness of the far lamp is increased by 1000 times 
	int				iBasePower;						// output para The basic power consumption of the system is increased by 1000 times 
	int				iBasePowerRatio;				// output para Basic power consumption coefficient of the system 
	int				iOtherPower;					// output para Other power consumption, actual power consumption increased by 1000 times 
	int				iOtherRatio;					// output para Other coefficient, multiple of other power consumption when calculating power consumption 
	int				iLimitPower;					// output para Limit the power consumption value, and increase the actual power consumption value by 1000 times 
}LedPowerLimit, *pLedPowerLimit;

typedef struct tagFaceOsdTimeFormat
{
	int             iSize;  // input para Structure size
	int             iCapType;  
	char            cYearText[LEN_8];  //Format symbol after year
	char            cMonthText[LEN_8]; //Format symbol after month
	char            cDayText[LEN_8];   //Format symbol after day
	char            cHourText[LEN_8];  //Format symbol after hour
	char            cMinText[LEN_8];   //Format symbol after min
	char            cSecText[LEN_8];   //Format symbol after sec
	char            cMilsecText1[LEN_8];//Format symbol after milsec1
	char            cMilsecText2[LEN_8];//Format symbol after milsec2
}FaceOsdTimeFormat, *pFaceOsdTimeFormat;

typedef struct tagFaceOsdWordOverlay
{
	int             iSize;        //input para Structure size
	int             iOsdDisplayIndex;   //
	int             iEnable;            //control context show
	char            pcOsdName[LEN_32];  //osd name
	int             iPosX;              //PosX
	int             iPosY;              //PosY
	int             iZoomScale;         //[0-500].100 represents no change
	int             iLineCharNum;       //Maximum characters per line
	int             iBlankCharNum;      //Number of starting spaces after line brea
	int             iOsdPosNo;          //osd Postion Number
	int             iCapType;           //capture type
	int             iFacePicType;       //small picture size:0,default;1.small;2.middle;3,big
}FaceOsdWordOverlay, *pFaceOsdWordOverlay;

typedef struct tagFaceOsdCommonDev
{
	int             iSize;  //input para Structure size
	int             iOsdType;//0-reserved, 1-mechanism code, 2-mechanism name, 3-capture image character overlay bit, 6-composite image character overlay bit, 7-face overlay OSD
	char            cCommonInfo[LEN_64];//ods content
	int             iCapType;//capture type
}FaceOsdCommonDev, *pFaceOsdCommonDev;

typedef struct tagImageLocation
{
        int            iSize; //input para Structure size
        int            iLocation; //0-normal,1-turnover,2-h_mirror,3-v_mirror,4-Video rotation
        int            iDirection; //Rotation direction 0-reserved, 1-clockwise, 2-counterclockwise
        int            iAngle; //The rotation angle range is 0-360, indicating the rotation angle
}ImageLocation, *pImageLocation;

typedef struct tagPtzResult
{
	int iSize;
	int iPtzP; //0~3600000 [0-360],accurancy:0.0001
	int iPtzT; //100000~1900000 [-90 - 90]accurancy:0.0001
	int iPtzZ; //0~100000 [0-1000],accurancy:0.01
}PtzResult, *pPtzResult;

typedef struct
{
	int         m_iStructSize;        //Structure size
	char        m_cVersion[LEN_32];       //Server version number,Kernel version, if the m_cVersionEx field is not empty, use m_cVersionEx first
	char		m_cUIVersion[LEN_32];	  //UI Server version number
	char		m_cSlaveVersion[LEN_32];  //From film version number
	char        m_cPlugInVersion[LEN_32]; //Plug-in version number 
	char		m_cSCMVersion[LEN_32];	  //Single chip version number
	char 		m_cSCGuiVersion[LEN_32];  //UI version number
	char		m_cMediaVersion[LEN_32];  //T2 Camera Media Version
	char		m_cMethodVersion[LEN_64];						//1 Method Version
	char		m_cCpldVersion[LEN_64];							//2 Cpld Version
	char		m_cDomeDriveVersion[LEN_64];					//3 DomeDrive Version
	char		m_cDigitalMovementVersion[LEN_64];				//4 Digital Movement Version
	char		m_cTradeP2PVersion[LEN_64];						//5 p2p Version
	char		m_cTradeOnvifVersion[LEN_64];					//6 Onvif Version
	char		m_cTradeItsVersion[LEN_64];						//7 Its Version
	char		m_cTrade28181Version[LEN_64];					//8 28181 Version
	char		m_cTradeZFZJVersion[LEN_64];					//9 
	char		m_cTradeH323Version[LEN_64];					//10
	char		m_cTradeRTSPVersion[LEN_64];					//11
	char		m_cTradeRTMPVersion[LEN_64];					//12
	char		m_cHpdVersion[LEN_64];							//13
	char		m_cFrontPanelVersion[LEN_64];					//14 front panel
	char		m_cAlgoModelVersion[LEN_64];					//15
	char		m_cIntelligentModuleVersion[LEN_64];			//16 Intelligent module Version
	char		m_cLandmarkVersion[LEN_64];						//17 Landmark Version
	char        m_cNetSdkVersion[LEN_32];						//
	char        m_cNetOcxVersion[LEN_32];						//
	char		m_cSecondDomeDriverVersion[LEN_64];				//18 2nd M3  Driver
	char		m_cEncrypChipSupportFirmwareVersion[LEN_64];	//19
	char        m_cIspVersion[LEN_64];							//20
    char        m_cFacePadM3Version[LEN_64];					//21 face pad m3
	char		m_cMobileModuleVersion[LEN_64];					//22 Lightweight acquisition is supported starting from 22 (including 22)
	char		m_cLowPowerChipVersion[LEN_64];					//23
	char		m_cAliPaymentAlogrithm[LEN_64];					//24
	char		m_c4KTrialFPGAVersionFromChip[LEN_64];			//25
	char		m_c4KTrialFPGAVersionFromVideo[LEN_64];			//26
	char		m_cMCUFirmwareVersion[LEN_64];					//27
	char		m_cElevatorMCUFirmwareVersion[LEN_64];			//28 Ladder control microcontroller firmware version number
	char		m_cElevatorMCUHardwareVersion[LEN_64];			//29 Ladder control microcontroller hardware version number
	char		m_cVersionExpand30[LEN_64];						//30
	char		m_cVersionExpand31[LEN_64];						//31
	char		m_cVersionExpand32[LEN_64];						//32
	char        m_cVersionEx[LEN_64];							//m_cVersion Kernel version extension field, compatible with the kernel version exceeding 32 bytes, the first 32 bytes of this field are the same as m_cVersion
}SERVER_VERSION;

#define BURN_BACKUP_FILE_ALL         0
#define BURN_BACKUP_FILE_ONLYPEN     1

#define RET_BURN_SUCCESS       0 //set successfully
#define RET_BURN_FAILED        1 //Setup failed
#define RET_BURN_RUNING        2 //Currently burning, configuration modification is not allowed


#define EASYDDNS_LINK_OFFLINE	0
#define	EASYDDNS_LINK_ONLINE	1
typedef struct tagEasyDDNSLinkState
{
	int iSize;
	int iLinkState;	//0:offline, 1:online
} EasyDDNSLinkState, *pEasyDDNSLinkState;

typedef struct tagModulePowerLimit
{
	int				iSize;				// output para structure size
	int				iLimitPower;		// output para Limit the total power consumption value, the actual power consumption value is expanded by 1000 times
	int				iModuleType;		// output para Module type, 0: infrared light, 1: white light, 2: laser light, 3-9: reserved
	int				iPowerRatio1;		// output para Module power consumption factor1, When the module is infrared or white light, it represents the power consumption value per unit brightness change of the low beam group, When the module is a laser light, it indicates the power consumption value of the laser light per unit brightness change, expand 1000 times actually,it is 0if not supported,Other modules are defined according to requirements
	int				iPowerRatio2;		// output para Module power consumption factor2, When the module is infrared or white light, it represents the power consumption value per unit brightness change of the high beam group, expand 1000 times actually,it is 0if not supported,Other modules are defined according to requirements
	int				iPowerRatio3;		// output para Module power consumption factor3, When the module is an infrared light, it indicates the power consumption value of the medium light group per unit brightness change, expand 1000 times actually,it is 0if not supported,Other modules are defined according to requirements
	int				iPowerRatio4;		// output para Module power consumption factor4, When the module is an infrared light or a white light, it indicates the power consumption value per unit brightness change of the super high beam group, expand 1000 times actually,it is 0if not supported,Other modules are defined according to requirements
	int				iLightID;			// output para Lamp group number, 0 means lamp group 1; 1 means lamp group 2
}ModulePowerLimit, *pModulePowerLimit;

typedef struct tagManualPortMap
{
    int  iSize;
    int  iHttpWanPort;			// http protocol external network mapping port number
    int  iRtspWanPort;			// rtspprotocol external network mapping port number
    int  iServerWanPort;		// private protocol external network mapping port number
    int  iHttpsWanPort;			// https protocol external network mapping port number
    int  iRtmpWanPort;		    // rtmp protocol external network mapping port number
} ManualPortMap, *pManualPortMap, ManualPortMapResult, *pManualPortMapResult;

#define OSDTYPE_TIME						0x01
#define OSDTYPE_TITLE						0x02
#define OSDTYPE_LOGO						0x04
#define OSDTYPE_ITS							0x05

typedef struct tagNorthAngle
{
	int iSize;
	int iAngle; //0~3600000 [0-360],accurancy:0.0001
	int iStatus;//Calibration status: 0: reserved, 1: calibrated, 2, uncalibrated
}NorthAngle, *pNorthAngle;

typedef struct tagIEEE8021X
{
	int iSize;
	int iLanNo; //0:lan1  1:lan2....
	int iEnable;	//0:not enable   1:enable
	int iConnectType;	//0:automic  1:manual
	int iEapType;		//0,EAP-MD5
	int iEapolVersion;	//1,IEEEStd 802.1X-2001  2,IEEEStd 802.1X-2004
	char cUserName[LEN_64];	//user name
	char cPassWord[LEN_64];	//password

}IEEE8021X, *pIEEE8021X;

#define    MAX_ADDRESS_TYPE			2
typedef struct tagCommonRtmp
{
	int iSize;
	int iStreamType;	//0:main 1:sub  2:three
	int iAddressType; //1Custom 2Non-custom 
	int iEnable; //	0:not enable  1:enable
	int iPort; //0~65535
	char cIpAddress[LEN_256]; //Ip Address
	char cUserName[LEN_64];	//user name
	char cPassWord[LEN_64];	//password
	char cKey[LEN_64];	//key
}CommonRtmp, *pCommonRtmp;

typedef struct tagIEEE8021XState
{
	int iSize;
	int iLanNo;			 //0:lan1  1:lan2....
	int iConnectState;	//0:not connect 1:connected  2:connecting 3:connect failed
}IEEE8021XState, *pIEEE8021XState;


typedef struct tagWaterSpeedFieldInfo
{
	int					iSize;			
	int					iChanNo;		//channel no
	int					iEnable;		//0-close;1-open
	int					iResult;		//output para:0-success;1-failed
}WaterSpeedFieldInfo, *pWaterSpeedFieldInfo;

#define MAX_AUTOTESTMULT_PARAM_NUM    128
typedef struct tagAutotestMultQuery
{
	int                 iSize;
	int					iChannelNo;			
	int					iTestItem;		//Debugging items:1-Calibration of PTG pot cover;
					                    //2-Calibration of PTG temperature; 3-Calibration of PTG distance;
	int					iParamNum;		                                
	char			    pcParam[MAX_AUTOTESTMULT_PARAM_NUM][LEN_65]; 
}AutotestMultQuery, *pAutotestMultQuery;

typedef struct tagAutotestMultResult
{
	int                 iSize;
	int					iChannelNo;			
	int					iTestItem;		//Debugging items:1-Calibration of PTG pot cover;
										//2-Calibration of PTG temperature; 3-Calibration of PTG distance;
	int					iTestResult;
	char                cTestInfo[LEN_65];
	int					iParamNum;		                                
	char			    pcParam[MAX_AUTOTESTMULT_PARAM_NUM][LEN_65]; 
}AutotestMultResult, *pAutotestMultResult;

#define MAX_TEMP_MODEL_TYPE 3
typedef struct tagVCATemDetect
{
	int                 iSize;
	int					iSceneID;						     //scene ID(0~31)
	int					iRuleID;						     //rule ID(0~15)
	int                 iValid;					             //0:invalid; 1:valid(default:0)
	int					iDisplayTemScaleEnable;			     //0:not display 1:display (default:0)
	int					iHighTemColor;						 //1:red 2:green 3:yellow 4:blue 5:purple 6:cyan 7:black 8:white (default:1) 
	int					iLowTemColor;						 //1:red 2:green 3:yellow 4:blue 5:purple 6:cyan 7:black 8:white (default:1) 		
	int					iModelType;						     //1:Ambient temperature difference alarm 2:Environmental high temperature alarm 3:human high temperature alarm	
	int					iTemUnit;						     //0:centigrade 1:Fahrenheit; 		
	int  				iTemThreshold;	                     //The threshold value of temperature alarm is determined according to the imodeltype, and the value is the actual temperature * 100 
	int					iWaitTime;                           //Unit: Second	
	int                 iTempLoseEnable;                     //Temperature abnormal alarm enable, 0-disable, 1-enable.(default:0)
}VCATemDetect, *pVCATemDetect;

typedef struct tagVcaScanList
{
	int                iSize;
	int                iVcaType;
	int                iSupport;                             //0-not support 1-support scan list
}VcaScanList, *pVcaScanList;

typedef struct tagVcaFireWork
{
	int               iSize;
	int               iSceneId;//range:[0-31],default:[0-15]
	int               iRuleID; //range:[0-15],default:0
	int               iValid;  //0:unvalid,1:valid
	int               iDisplayRule;//0:not display,1:display
	int               iDisplayStat;//0:not display,1:display
	int               iDisplayTarget;//0:not display,1:display
	int               iColor;      //1:red 2:green 3:yellow 4:blue 5:purple 6:Cyan 7:black 8:white   (default:2) 
	int               iAlarmColor; //1:red 2:green 3:yellow 4:blue 5:purple 6:Cyan 7:black 8:white   (default:1) 
	int               iFireSensitiv;//fire sensitive,range:[0-100],default:50
	int               iSmogSensitiv;//smoke sensitive,range:[0-100],default:50
	int               iModelType;//fire work test model:0:default,1:fire point detection,2:Smoke detection,3:fire point detection or Smoke detection,4:fire point detection and Smoke detection
	int               iWaitTime;//find alarm waiting time,range[0-600]s,default:0
}VcaFireWork, *pVcaFireWork;


#define  MAX_MASKAREA_TYPE  4
#define  MAX_MASKAREA_NO    48
typedef struct _tagMaskAreaEnable
{
	int             iSize;						//size of struct
    int             iMaskType;                  //0-reserved, 1-pyrotechnic detection - fire point shielding area, 2-pyrotechnic detection - Smoke shielding area, 3-temperature detection shielding area
	int             iEnable;                    //0:unenable  1:enable  (default:0)
}MaskAreaEnable, *pMaskAreaEnable;

#define SDK_MAX_MASKAREA_NUM   12
typedef struct _tagMaskAreaPara
{
	int             iSize;
    int             iMaskType; //0-reserved, 1-pyrotechnic detection - fire point shielding area, 2-pyrotechnic detection - Smoke shielding area, 3-temperature detection shielding area
    int             iAreaNo;//AreaNo:1-48
	vca_TPolygonEx  tPoint;
}MaskAreaPara, *pMaskAreaPara;


typedef struct tagSingleScreenCalParam
{
	int                 iChanNo;
	TPoint              tPoint;               
}SingleScreenCalParam, *pSingleScreenCalParam;

#define MAX_CALIBRATION_SCREEN_COUNT    32
typedef struct tagCalibrationInfo
{
	int                     iSize;           
	int                     iCalPtCount;	   //Calibration points count, max value 16.
	int                     iCalPtNo;          //Current calibration point number, 1~16.
	int                     iCalScreenCount;   //Screens count of calibration channel, max value 32.
	SingleScreenCalParam    tParam[MAX_CALIBRATION_SCREEN_COUNT]; //Every screen parameter, including channel number & points information corresponding to the each screen.
}CalibrationInfo, *pCalibrationInfo;

typedef struct tagVisualRange
{
	int iSize;
	int iRange;				//visual range
	int iHview;				//hortional view angle, 0~36000
	int	iVview;				//vertical view angle, 0~36000
	int iChannel;
}VisualRange, *pVisualRange;

#define VIDEO_CONVOER_AREA			8	//Number of video occlusion areas

typedef struct tagVideoCover
{
	int			iSize;
	int			iStreamNo;
	CommonRECT tRect[VIDEO_CONVOER_AREA];
}VideoCover, *pVideoCover;

typedef struct tagRadarStatusInfo
{
	int		iSize;			
	int		iType;						//radar type 0-reserve  1-Chuansu Radar
	char	cRadarVersion[LEN_64];		//Version
	int		iRadarStatus;				//Status 1-online, 0-offline
}RadarStatusInfo, *pRadarStatusInfo;

typedef struct tagTemperatureScaleType
{
	int			iSize;
	int         iChanNo;
	int         iTempStandard;          //temperature scale type, 0-reserved, 1-celsius, 2-fahrenheit, 3-kelvin 
}TemperatureScaleType, *pTemperatureScaleType;

typedef struct tagSingleBlackbodyParam
{
	int         iBlackBodyId;           //black body ID
	int         iBlackBodyTemp;         //temperature value * 100
	int         iBlackBodyTempUnit;     //temperature unit: 0-reserved, 1-celsius, 2-fahrenheit, 3-kelvin
	int         iBlackBodyDistance;     //unit: cm
	CommonRECT  tRect;
}SingleBlackbodyParam, *pSingleBlackbodyParam;

#define MAX_BLACKBODY_COUNT         2
typedef struct tagBlackbodyCorrection
{
	int			iSize;
	int         iChanNo;
	int         iBlackBodyCorrectEnable;//black body correct enable: 0-disable, 1-enable   
	int         iBlackBodyCorrectType;  //0-reserved, 1-single correction, 2-continuous correction 
	int         iBlackBodyNum;          //black body number: 1 or 2
	SingleBlackbodyParam tParam[MAX_BLACKBODY_COUNT];
}BlackbodyCorrection, *pBlackbodyCorrection;

typedef struct tagBodyTempCorrect
{
	int			iSize;
	int         iChanNo;
	int         iBodyTempCorrectEnable;          //body temperature correction enable:  0-disable, 1-enable 
	int         iBodyTempCorrectSensitivity;     //body temperature correction sensitivity: 0-100
}BodyTempCorrect, *pBodyTempCorrect;

typedef struct tagIntelligentCorretct
{
	int			iSize;
	int         iChanNo;
	int         iIntelligentCorrectEnable;		 //intelligent correction enable: 0-disable, 1-enable
	int         iIntelligentCorrectSensitivity;  //intelligent correction correction sensitivity: 0-100
}IntelligentCorretct, *pIntelligentCorretct;

typedef struct tagVcaScanArea
{
	int			iSize;
	int			iSceneId;		//scene id 0-15
	int			iOrderTyp;		//0:top area, 1:bottom area, 2:left area, 3:right area
	int			iCmdType;		//commond type, 0:set, 1:call
}VcaScanArea, *pVcaScanArea;

typedef struct tagVcaScanPara
{
	int			iSize;
	int			iSceneId;		//scene id 0-15
	int			iMode;			//scan type,0:manual, 1:auto
	int			iWaitTime;		//wait time (s)
	int			iPanStep;		//Pan Step [0,36000],Corresponding floating point range [0,360], unit: degree,(software use divide by 100), accuracy: 0.01
	int			iTiltStep;		//Tilt Step [0--9000],Corresponding floating point range [0,90], unit: degree,(software use divide by 100), accuracy: 0.01
}VcaScanPara, *pVcaScanPara;

typedef struct tagRtmpClientLinkState
{
    int				iSize;							// structure size
    int				iStateValue;					// connection status value
} RtmpClientLinkState, *pRtmpClientLinkState;

#define RADAR_EVENT_TYPE_PARK			1
#define RADAR_EVENT_TYPE_CONGESTION		2
#define RADAR_EVENT_TYPE_MAX			3
typedef struct tagRadarEventPara
{
	int					iSize;
	int					iChanNo;		//channel no
	int					iEventType;		//0- reservation 1- parking event 2- congestion event
	int					iTime;			//iEventType=1 range [1,43200], Unit s
										//iEventType=2 range [1,3600], Unit s
}RadarEventPara, *pRadarEventPara;

#define RADAR_ROAD_MAXNUM		24
#define RADAR_CROSS_SECTION		 8

typedef struct tagRadarRoadDir
{
	int				iId;		//[0,11]
	int				iDir;		//0 - Toward lane, 1 - Toward lane
}RadarRoadDir, *pRadarRoadDir;

typedef struct tagRadarCrossSection
{
	int				iId;		//Section Id, range [0,3]
	int				iPos;		//section location, range [0,250], The default value of 0 means that no section is configured, and the unit is m
}RadarCrossSection, *pRadarCrossSection;

typedef struct tagRadarDevicePara
{
	int					iSize;
	int					iChanNo;							//channel no
	int					iRadarType;							//1-Chuansu Radar
	int					iRoadNum;							//number of lanes [1,12]
	int					iRadarRoadWidth;					//Lane width [100,400]	unit: cm
	RadarRoadDir		tRoadDir[RADAR_ROAD_MAXNUM];		//Lane direction
	int					iRadarMeasureMax;					//Ranging upper, range [100,28000], Defaults 25000; unit:cm
	int					iRadarMeasureMin;					//Range lower limit, range [100,25600], Defaults 3000; unit:cm
	int					iCrossSectionNum;					//number of sections
	RadarCrossSection	tCrossSection[RADAR_CROSS_SECTION];	//Section information
	int					iRadarHeight;						//Radar Installation Height Range[100, 1000] Default value 700 unit: cm
	int					iRadarAngleDelta;					//Radar Angle Correction Range [0,20000] Default value 10000 Unit(degree*100) (Actual corresponding range [-100degree,100degree])
	int					iRadarCoordDelta;					//Radar coordinate correction range [0,2000], default value is 1000 unit cm (actual corresponding range [-1000,1000])
	int					iTrafficJamStartLine;				//Congestion judgment starting position Range [0,250], default value 0, unit m
	int					iTrafficJamTerminationLine;			//Congestion judgment termination position range [0,250], default value 0, unit m
	int					iQueueLengthThreshold;				//Queue length threshold range [0,8], default value 0
	int					iTrafficJamCarNumber;				//Congested vehicle threshold range [0,128], default value 0
	int					iLsolationBeltDriveway;				//The lane where the isolation belt is located Range [0,12], the default value is 0
	int					iLeftToTheLane;						//Number of oncoming lanes on the left Range [0,8], the default value of 0 means all oncoming lanes
	int					iNonmotorValue;						//Non-motor vehicle filtering threshold at intersection Range [0,20], default value 0; corresponding range [-10,10], -10 does not filter, the larger the value, the stronger the filtering effect
	int					iMotorValue;						//The non-motor vehicle filtering threshold of the traffic lane Integer, the range is [0,20], the default value is 0; the corresponding range is [-10,10], -10 does not filter, the larger the value, the stronger the filtering effect
	int					iShieldDistance;					//Reflection shielding distance [0,250], unit m, default value 80,0 means this function is invalid
}RadarDevicePara, *pRadarDevicePara;	

#define MAX_CROP_NUM 2
typedef struct _tagCropCoding
{
	int                iSize;
	int                iEnable;                             //0: Disable; 1: Enable
	TPoint             tPoint[MAX_CROP_NUM];                //It is expressed in ten thousand percent, and the value ranges from 0 to 10000. The actual resolution of the rectangular frame is at least 352*288, Region vertex coordinates
}CropCoding, *pCropCoding;

#define MAX_VAR_GAUGE_POINT_NUM		8

typedef struct tagVirGaugedIs
{
	int					iSize;
	int					iEnable;		//0, off; 1, on 
	int					iResult;		//0, setting succeeded; 1, setting failed
}VirGaugedIs, *pVirGaugedIs;

#define  MAX_VIDEO_COVER_EX     4
typedef struct tagVideoCoverEx
{
	int					iSize;
	int					iStreamNo;
	int					iAreaCnt;		//effictive area count
	CommonRECT			tCommonRECT[MAX_VIDEO_COVER_EX];		//area point
}VideoCoverEx, *pVideoCoverEx;

typedef struct __tagInterestedArea
{
	int iSize;
	int iIndex;
	int iEnable;
	int iAbsQp;
	int iQp;
	int iLeft;
	int iTop;
	int iRight;
	int iBottom;
	int iDstFrameRate;	//destination frame rate,1-current framerate
}TInterestedArea, *pTInterestedArea;

typedef struct __tagVcaFlowSpeedParam
{
	int					iSize;
	int					iChanNo;
	VCARule			    tRule;
	int		            iDisplayRule;	
	int                 iColor;
	int                 iSensitive;
	int                 iLinkRecord;
	int              	iCruiseAddMode;
	int              	iCruiseNum;
	int                 iInterval;
	vca_TPolygonEx      tPonit;
	int                 iApplyScene;	//0: large scene 1: small scene
	int                 iDetectStep;	//0 ~ 100000 unit mm, valid when icruiseaddmode is automatic
	int                 iMiddleWidth;	//0-20000 unit mm
	int                 iDetectAltitude;//The elevation unit of the initial detection area is mm, and the actual value range is [- 10000000 ~ 10000000]. If it is sent on the network, add 10000000, and then subtract 10000000 after the software value
	vca_TLine			tLinePonit;
	int                 iHorizontalWidth;	//Horizontal  Width
	int                 iVerticalWidth;		//Vertical  Width
	int                 iHypotenuseWidth;	//Hypotenuse  Width
	int                 iAngelInputMode;	//0: enter slope angle 1: enter right angle slope
	int                 iNightFocusMode;	//0: off 1: on
	int                 iWaterSpeedDirEnable;	//0: Not Enable 1: Enable
	vca_TLine			tWaterSpeedDirPoint;
	int                 iWaterSpeedRatio;	//Water Speed Ratio, (0,1000]
	int                 iFilterSensitivity;	//int	filter sensitivity	0~100 
	int              	iLinkAreaType;	//int	Type of water level linkage detection area 0-No linkage 1-Left linkage in flow direction 2-Right linkage in flow direction 3-Bilateral linkage
	int              	iMinSpeed;	//int	Minimum flow rate limit -300000~300000, unit: mm/s
	int              	iMaxSpeed;	//int	Maximum flow rate limit -300000~300000, unit: mm/s
	int             	iDisplayType;	//int	Flow rate display type 0 - Instantaneous flow rate 1 - Average flow rate
	int                 iWaterLevelThreshold;//int Range: -10000000~10000000, unit: mm
	int                 iDetectMode;          //Flow rate detection mode 0-Reserved 1-Auto 2-Low speed 3-High speed
	int                 iTrackFrameNum;       //Detection and tracking frame number Range: 2-10 iDetectMode=1, 4, 5, 6 mode is valid
	int                 iFieldOfVision;       //Velocity detection field size 0-Retain 1-Large 2-Small
	int                 iCorrlevel;           //Flow rate curve correction level 0-reserved Range: 1-100
	int					iStartDir;            //Flow velocity detection starting point direction 0-Reserved 1-Same direction (detection facing the starting point direction) 2-Reverse (detecting the direction away from the starting point)
	int					iLightCtrl;			//int	Fill light strategy during detection 0-off 1-on
	int					iDeflection;		//Night detection angle Effective when iLightCtrl=1, range: 0-90 degrees
	int					iTimeoutEnable;		//Flow rate detection timeout clear 0 to enable 0-reserved 1-on 2-off
	int					iTimeoutDuration;	//Flow rate detection timeout period Effective when iTimeoutEnable=1, unit: minute, range: 1-65535
    int                 iAutoDetectAreaType; //Automatic flow rate detection area type: "When the automatic mode is effective in a large scene (iApplyScene=0 iCruiseAddMode=0), value description: 0- Keep 1- According to the start and end area 2- According to the range with water"
    int                 iWaterAreaEnable;    //Enabling with water range limitation is effective when iAutoDetectAreaType=2, 0- retained 1- enabled 2- not enabled
    int                 iWaterAreaStart;     //The starting distance of the water range is valid when iWaterAreaEnable=1, with a range of 0 to 100000000, in millimeters
    int                 iWaterAreaEnd;       //The end distance of the water range is valid when iWaterAreaEnable=1, with a range of 0 to 100000000, in millimeters
    int                 iSurfaceWaterSpeedDis; //Surface flow rate display 0- retained, 1- displayed, 2- not displayed
    int                 iAutoCalcDetectStep;    //Automatically calculate detection step size 0-reserved, 1-on, 2-off
}VcaFlowSpeedParam, *pVcaFlowSpeedParam;

#define MAX_PRESET_NUM_EX			32

// (water level detection) RULEEVENT15
#define MAX_REFERPOINT_NUM			10
#define	EVENT_BUF_RESERVED			2048			//reserve size
#define MAX_WATER_SAMPLE_POINT		16


typedef struct tagWaterRange // level range
{
	int iStart;			// start range
	int iEnd;			// End range
} WaterRange;

typedef struct tagReferPoint // The water level reference
{
	int iPointX;		// abscissa
	int iPointY;		// ordinate
	int iValue;			// The reading on the ruler
}ReferPoint;

typedef struct tagWaterPresetInfo
{
	int                 iSize;
	int iPresetId;					// Preset ID
	WaterRange stGaugeRange;		// Water level range iStart: iEnd
	CommonRECT rcGaugeRect;			// Diagonal coordinate of the scale area
	CommonRECT rcAssistRect;		// auxiliary area diagonal coordinates
	CommonRECT rcGaugeLine;			// Coordinate of the ruler reference line
	int iReferNum;					// number of reference points
	ReferPoint stReferPoint [MAX_REFERPOINT_NUM]; // reference points 1, 2, 3
}WaterPresetInfo;

#define  MAX_RULE_REGION_NUM	4
typedef struct vca_tLeaveDetect
{
	int iValid;						// Whether this event detection is valid, 0: invalid 1: valid
	int iLeaveAlarmTime;			// off-duty alarm time, 60 ~ 3600, in seconds, the default: 120S
	int iRuturnClearAlarmTime;		// back to the police alarm time, 10 to 300, in seconds Default: 15S
	int iAreaNum;					// Total number of rule fields, 1 ~ 4
	vca_TPolygonEx		stRegion[MAX_RULE_REGION_NUM];			//	 Range	
}vca_tLeaveDetect, *LPvca_tLeaveDetect;

typedef  struct WaterSamplePoint
{
	int iSize;
	VCARule	stRule;
	vca_TDisplayParam	stDisplayParam;		//Parameter dispaly
	int iSamplePointId;
	int iSnapInterval;
	int iBaseValue;			//base water level value
	int iCurrentPresetId;	//current preset id
	int	iGaugeType;			//Gauge type:0-Reserved, 1-Wide gauge,New gauge, 2-Narrow gauge,Old gauge, 3-Special water ruler, self-calibration 4-gauge-type-squad 5-gauge-type-pile
	int iPresetCount;
	WaterPresetInfo stPresetInfo[MAX_PRESET_NUM_EX];
	int	iGaugeLength;
	int iGaugeCount;        //this param is valid when the gauge type is pile gauge
	int iDirection;         //0:left 1:right
	int iVirGaugeMode;		//Virtual Gauge Detect Mode 0-algorithm detection mode 1-manual calibration mode
	int iVirGaugePointNum;  //2--8,Effective in manual calibration mode 
	vca_TPoint tVirGaugePoint[MAX_VAR_GAUGE_POINT_NUM];
	int iCurGaugeNo;        //0:invalid  >0 is Gauge Num
	int iSnapPresetEnable; //Snap interval enable
	int iSnapPresetNo;     //Snap interval No
	int iGaugeMinScale;    //the minize Scale(Unit:cm,range:0-20,0:auto)
	int iGaugeCalibIntervel; //5-1440 (unit:min) 
	int iDetDisturbFlag; //0-default,1--close 2--detect human default:1
}WaterSamplePoint, *LPWaterSamplePoint;

#define BANDWIDTH_ADAPTING         0    // 20M/40M adaptive
#define BANDWIDTH_FIX              1    //Fixed 20M bandwidth
#define MAX_WIFI_AP_CLIENT        16


//Query/reply AP client device list
typedef struct tagWIFIAPClientResult
{
    int     iSize;              // structure size
    int	    iCount;             // total number
    int     iNo;                // The current sequence number starts from 0
    char    cDevName[LEN_64]; // device name
    char    cIp[LEN_64];      // ip address
    char    cMac[LEN_64];     // mac address
    int     iSpeed;            // speed Mbps
    int     iBandWidth;        // bandwidth BANDWIDTH_ADAPTING/BANDWIDTH_FIX
    int     iConnectTime;       // connection time s

} WIFIAPClientResult, *pWIFIAPClientResult;


typedef struct tagWifiAPClientList
{
    int				    iSize; // structure size
    WIFIAPClientResult	tResult[MAX_WIFI_AP_CLIENT];      
}WifiAPClientList, *pWifiAPClientList;

#define SPEED_ADAPTING         0    // 20M/40M adaptive
#define SPEED_FIX              1    //Fixed 20M bandwidth
#define MAX_WIFI_SEARCH_AP     32

typedef struct tagWIFISearchAPResult
{
    int     iSize;               // structure size
    int     iCount;              // total number
    int     iNo;                 // The current sequence number starts from 0
    char    cESSID[LEN_33];      //ESSID  LEN_33
    char    cEncryption[LEN_16]; //wifi encrypttion flag; NULL no encryption,"WEP" encryption
    int     iChannel;            // 0,Auto,1~13,Channel 1 to Channel 13.
    int     iRSSL;               // Mbps
    int     iSpeed;              // speed Mbps SPEED_ADAPTING/SPEED_FIX

} WIFISearchAPResult, *pWIFISearchAPResult;

typedef struct tagWIFISearchAPResultList
{
    int		            iSize;   // structure size
    WIFISearchAPResult  tResult[MAX_WIFI_SEARCH_AP];
} WIFISearchAPResultList,*pWIFISearchAPResultList;

#define LOCATION_NEM						1	//Intersection number/Location name
#define LANE_NUMBER							2	//lane number/zone name
#define DEVICE_NUMBER						3	//device number/device name
#define DRIVE_DIRECTION_TYPE				4	// driving direction type; 
#define DICTIONARY_VEHICLE_TYPE				5	//Vehicle Type; 
#define SNAP_TYPE							6	//Capture type; 
#define VEHICLE_BRAND						7	//Vehicle Brands; 
#define VEHICLE_PLATE						8	//license plate; 
#define VEHICLE_COLOR						9	//the color of car
#define PIC_NAME_FORMATE					10	//image name format; 
#define PLATFORM_VERSION					11	//Platform version; 
#define VEHICLE_SUB_BRAND					12	//Vehicle sub-brand; 
#define EXPORT_PIC_ROUTE_FORMATE			13	//export image path format; 
#define PLATFORM_TYPE						14	//Platform type; 
#define DEVICE_MODE							15	//Device model; 
#define LED_INSERT_LABEL_ITEM				16	//Led character overlay to quickly insert label items; 
#define LED_DEV_MODE						17	//Led device type; 
#define LED_HINT_MODE						18	//Led prompt mode; 
#define SCH_ALRAM_MODE						19	//Armed Alarm Type
#define SEPARATOR_TYPE						20	//delimiter type; 
#define FTP_UPLOAD_TYPE						21	//FTP upload file type; 
#define VEHICLE_FORM						22	//vehicle shape; 
#define OSD_COLOR							23	//OSD font color; 
#define LANE_TYPE							24	//Lane Type; 
#define PLATE_COLOR							25	//license plate color; 
#define ITS_LOG_LEVEL						26	//traffic log level; 
#define CAM_NAME							27	//camera name; 
#define LOCATION_NAME						28	//intersection name; 
#define OSD_OVERLAY_TYPE					29	//Osd overlay info type; 
#define MD_CARD_VERSION						30	//Mq bayonet version; 
#define MD_ILLEGAL_VERSION					31	//MQ illegal version; 
#define COMPOSTION_VIDESIZE_TYPE 			32	//Composite Resolution Type

#define MAX_DATA_PIC_ITEM  10

typedef struct tagDataDicionaryItem
{
	int		            iSize;   // structure size
	int					iFuncType;		//function type, as above
	int		            iTotal;   // Total number of queries
	int		            iIndexNo;   // Field index 0~(N-1)
	int		            iFuncTypeValueNo;   // current number
	char				cParam[LEN_128];   // String description, the content format is defined according to the specific iFuncType and iFuncTypeValueNo
}DataDicionaryItem,*pDataDicionaryItem;


#define			MAX_HINT_INFO_TYPE_NUM   2
typedef struct tagHintInfo
{
	int		            iSize;   // structure size
	int					iHintType;//Prompt Type 0: Car 1: No Car
	char				cDisplayInfo[LEN_128];
	int					iHintTime;		//Prompt time, unit: second
} HintInfo,*pHintInfo;


typedef struct tagLedDevOsdInfo
{
	int     iSize;               // structure size
	int     iIdNum;              // No display, kernel assignment, default 0 when adding, transparent transmission according to the acquired value when editing and deleting (starting from 1) (back-end use)
	int     iActionType;         // 0: add, 1: edit, 2: delete 
	int		iLedTypeId;			//The application type number of the LED screen (corresponding to the serial number iFuncTypeValueNo of the DATADICTIONARYITEM query type 17), starting from 1, such as: 1-road warning screen, 2-congestion screen, 3-speeding screen, or 1-speeding screen, 2-road warning screen, the specific value depends on the DATADICTIONARYITEM query and report
	char    cLedDevNo[LEN_64];  //prompt screen number
	char    cledDevName[LEN_128];  //prompt screen name
	int     iAlarmTypeId;            // Prompt mode, prompt mode (corresponding to the serial number iFuncTypeValueNo of DATADICTIONARYITEM query type 18), starting from 1, such as: 1-road warning
	int     iFontWidth;               // font width  16,24,26,28,30,32,48,64
	int     iFontHeight;              // font height  16,24,26,28,30,32,48,64
	int     iFontColor;				//Font color The font color of the LED screen (corresponding to the serial number iFuncTypeValueNo of DATADICTIONARYITEM query type 23), starting from 1, such as: 1-red
	char    cLedSize[LEN_64];		//Screen size For example: 800*600 (Led device foreign key association)
	HintInfo tHintInfo[MAX_HINT_INFO_TYPE_NUM];//By default tHintInfo[0] has a car tHintInfo[1] has no car
	int		iActionResult;		//Operation return status 0: success, -1: failure
} LedDevOsdInfo, *pLedDevOsdInfo;

typedef struct tagLedDevOsdParamList
{
	int		            iSize;   // structure size
	int					iTotal;
	int					iIndexNo;		//Prompt time, unit: second
	LedDevOsdInfo       tLedDevOsdInfo;
} LedDevOsdParamList,*pLedDevOsdParamList;

#define RADAR_PARAMID_MAXNUM 256
typedef struct tagRadarAdvancedPara
{
	int		iSize;			
	int		iChanNo;
	int		iParamID;			//radar paramID 0-255
	char	cValue[LEN_64];		//paramID Value
}RadarAdvancedPara, *pRadarAdvancedPara;

#define LED_DEVICE_MAX_NUM		10

#define LED_ACTION_TYPE_ADD		0
#define LED_ACTION_TYPE_EDIT	1
#define LED_ACTION_TYPE_DEL		2
#define LED_ACTION_TYPE_TEST	3
#define LED_ACTION_TYPE_QUERY	4
#define LED_ACTION_TYPE_MAX		5

typedef struct tagLedDevInfo
{
	int     iSize;               
	int		iChanNo;
	int     iIdNo;					//reserved
	char    cLedDevNo[LEN_64];		//prompt screen number
	char    cLedDevName[LEN_128];   //prompt screen name
	int		iLedDevType;			//Application type of prompt screen
	int     iLedDevWidth;           //screen width unit: pixel(1-10000)
	int     iLedDevHeight;          //screen height unit: pixel(1-10000)
	int     iLedDevModel;			//Prompt screen model
	char    cIpAddr[LEN_64];		//IP address
	int		iPort;					//The port number
}LedDevInfo, *pLedDevInfo;

typedef struct tagLedDevReply
{
	int		            iSize;
	int					iChanNo;
	int					iActionType;		//opt type 0: add, 1: edit, 2: delete, 3: test
	char				cLedDevNo[LEN_64];			//prompt screen number
	int					iActionResult;		//Operation returns status 0: success, 1: failure
}LedDevReply,*pLedDevReply;

typedef struct tagLedDevParamResult
{
	int		            iSize;   
	int					iTotal;
	int					iIndexNo;
	LedDevInfo			tLedDevInfo;
}LedDevParamResult,*pLedDevParamResult;

typedef struct tagLedDevParamOpt
{
	int		            iSize;   
	int					iActionType;		//opt type 0: add, 1: edit, 2: delete, 3: test, 4, query
	LedDevInfo			tLedDevInfo;
}LedDevParamOpt,*pLedDevParamOpt;

#define MAX_RADAR_CALIBRATE_POINT_NUM		16

typedef struct tagRadarPointInfo
{	
	vca_TPoint			tVideoPosition;	//Ten thousandth ratio coordinate
	vca_TPoint			tRealPosition;	//Value [0~100000] corresponds to [-50000cm~50000cm] Value 50000 corresponds to 0cm
}RadarPointInfo, *pRadarPointInfo;

typedef struct tagItsRadarCalibrate
{
	int		            iSize;   
	int					iChanNo;
	int					iPointNum;								  //point Number
	RadarPointInfo     	tPoints[MAX_RADAR_CALIBRATE_POINT_NUM];   //point info
}ItsRadarCalibrate, *pItsRadarCalibrate;

typedef struct tagBlackBodyDetect
{
	int		iSize;   
	int		iChanNo;
	int		iEnable;		//0-disenable 1-enable
	int		iThreshold;		//[0-100]
	int		iSharkTime;		//[0-100s] unit:s
}BlackBodyDetect, *pBlackBodyDetect;

typedef struct tagDefaultDevParam
{
	int		iSize;   
	int		iChanNo;
	int		iType;			//input para 1-Restore the thermal imaging module to default 2-Restore the FDD module of the 4G small cell to the factory 3-Restore the TDD module of the 4G small cell to the factory 4-Restart the FDD module of the 4G small cell 5-Restart the TDD module of the 4G small cell
	int		iResult;		//output para 0-success,1-failed
}DefaultDevParam, *pDefaultDevParam;


typedef struct tagWaterSpeedDeteUpdate
{
	int		iSize;   
	int		iSceneId;		//0~31 
	int		iDetectStep;	//0~100000,mm		
}WaterSpeedDeteUpdate, *pWaterSpeedDeteUpdate;

typedef struct tagWaterSpeedDeteUpdateResult
{
	int		iSize;   
	int		iSceneId;		//0~31 
	int		iDetectStep;	//0~100000,mm		
	int		iResult;	//0-succ 1-failed		
}WaterSpeedDeteUpdateResult, *pWaterSpeedDeteUpdateResult;

	
typedef struct tagSmallCellInfo
{
	int     iSize;
	int     iTerminalType;     //Module type in 4G small base station,0-FDD 1-TDD	
	int     iIsDspHearbeatRecv;//if Receive Dsp heart beat,0:no,1:yes
	int     iRfEnable;         //RF status 0 indicates RF off, 1 indicates RF on
}SmallCellInfo, *pSmallCellInfo;

typedef struct tagSmallCellImsi_Notify
{
	int      iSize;
	int      iDeviceId;       //Device ID
	int      iMsgId;          //Msg ID,prevent overlap
	int      iTime;           //timestamp
	char     pcImsiNo[LEN_32];
	int      iOwnerProvince;  //Provice Code
	int      iOwnerCity;      //City Code
	int      iOwnerOperator;  //0-Unknown 1-Mobile 2-Unicom 3-Telecom
	int      iAccessType;     //1-EpsAtt 2-EPSImsiAtt 6-EpsEmerAtt 16-Tau 17-TaLau 18-TaLauImsi 19-PeriU 24-TaUBr 25-TaLaUBr 26-TaLaImsiBr 27-PeriUBr
	int      iBaseStationType;//1-FDD 2-TDD
	char     pcImeiNo[LEN_32];
	char     pcStmsiNo[LEN_32];
	int      iLibCheck;       //0-under list 1-black list 2-white list
	int      iIsRealTime;     //1-upload ontime 2-upload storage
	int      iIsOwnerWarn;    //1- Place of attribution warning 2- Not place of attribution warning
}SmallCellImsi_Notify, *pSmallCellImsi_Notify;

typedef struct tagVcaHDSchedule
{
    int     iSize;
    int     iSceneId;               // When the upper 16 bits are 0, the lower 16 bits indicate intelligent analysis, and the range is 0~31; when the upper 16 bits are 1, the lower 16 bits indicate alert, and the range is 0~3
    int     iType;			        //Template Type 0=Reserved, 1=General, 2=Short Frame, 3=Long Frame
    int     iEnable;		        //0=disable, 1=enable
    int     iDayId;			        // day template id, -1=invalid, range [0,31]
    int     iNightId;			    // night template id, -1=invalid, range [0,31]
	int     iColor2Gray;			//Linked Color to Black 0-Reserved 1-Black and White 2-Normal
} VcaHDSchedule, *pVcaHDSchedule, VcaHDScheduleResult, *pVcaHDScheduleResult;

#define MAX_VCA_FOCUS_AREA 17
typedef struct tagVcaFocusArea
{
    int                 iSize;
    int                 iSceneId;                   // When the upper 16 bits are 0, the lower 16 bits represent intelligent analysis, and the range is 0~31. When the upper 16 bits are 1, the lower 16 bits represent alert, and the range is 0~3.
    int                 iAlgType;                   // 0-Reserved 1-Face 2-Structured
    int                 iEnable;                    // 0-disable 1-enable
    int	                iAreaNum;                   //Number of areas Value range [0-16]
    vca_TPolygonEx		stAreas[MAX_VCA_FOCUS_AREA];	
} VcaFocusArea, *pVcaFocusArea, VcaFocusAreaResult, *pVcaFocusAreaResult;

#define MAX_PLATE_FILTER_TYPE_NUM		2
#define MAX_PLATE_FILTER_NUM			32
typedef struct tagItsPlateFilterParam
{
	int		iSize;
	int		iChanNo;
	int		iFilterType;									//Filter type: 0-white list, 1:-blacklist
	int		iPlateFilterNum;								//Filter num, max 32
	char	cPlateFilterInfo[MAX_PLATE_FILTER_NUM][LEN_32];	//Plate Filter Info
}ItsPlateFilterParam, *pItsPlateFilterParam;

typedef struct tagTemperaturePosition
{
	int		iSize;
	int		iTempPosition;									//0-reserved, 1-face, 2-eye socket
}TemperaturePosition, *pTemperaturePosition;

typedef struct tagCalibrateCheck
{
    int					iSize;			
    int					iSceneId;		    // 0-32
    int					iStartPointX;		//Ten thousandth ratio coordinate 0-10000
    int					iStartPointY;		//Ten thousandth ratio coordinate 0-10000
    int					iEndPointX;			//Ten thousandth ratio coordinate 0-10000
    int					iEndPointY;			//Ten thousandth ratio coordinate 0-10000

}CalibrateCheck,*pCalibrateCheck;

typedef struct tagCalibrateCheckResult
{
    int					iSize;			
    int					iSceneId;		    // 0-32
    int					iStartPointX;		//Ten thousandth ratio coordinate 0-10000
    int					iStartPointY;		//Ten thousandth ratio coordinate 0-10000
    int					iEndPointX;			//Ten thousandth ratio coordinate 0-10000
    int					iEndPointY;			//Ten thousandth ratio coordinate 0-10000
    int                 iResult;			// 0-SUCCESS,1-FAILED
} CalibrateCheckResult, *pCalibrateCheckResult;

typedef struct tagWirelessSilent
{
	int						iSize;
	int						iRestartTime;						//restart time
	int                     iResult;			                // 0-SUCCESS,1-FAILED
}WirelessSilent, *pWirelessSilent;
#define WATER_FLOW_CONTROL_TYPE_DEFAULT		0
#define WATER_FLOW_CONTROL_TYPE_ADD	        1
#define WATER_FLOW_CONTROL_TYPE_EDIT		2
#define WATER_FLOW_CONTROL_TYPE_DEL		    3
#define WATER_FLOW_CONTROL_TYPE_MAX		    4
typedef struct tagWaterFlowRef
{
	int  iSize;
	int  iControl; //0 keep, 1 add, 2 edit, 3 delete
	int  iNum;     //Numbering	1~1000
	int  iWaterLevel;//Water level value -10000000~10000000, unit: mm
	int  iWaterFlow;//Water flow value 0~100000000, unit: cubic decimeter/second (dm3/s)
	int  iWaterSpeed;//Water flow rate 0~30000, unit: mm/s
	int	 iPondage;//Storage capacity 0 to 100000000. The actual value is floating point. The value is multiplied by 100. The unit is 10,000 cubic meters
}WaterFlowRef, *pWaterFlowRef;

typedef struct tagWaterFlowRefResult
{
	int  iSize;
	int  iControl; //0 keep, 1 add, 2 edit, 3 delete
	int  iNum;     //Numbering	1~1000
	int  iWaterLevel;//Water level value -10000000~10000000, unit: mm
	int  iWaterFlow;//Water flow value 0~100000000, unit: cubic decimeter/second (dm3/s)
	int  iResult;   //0-success 1-exceeding the maximum number limit error 2-setting the parameter out of range error
	int  iWaterSpeed;//Water flow rate 0~30000, unit: mm/s
	int	 iPondage;//Storage capacity 0 to 100000000. The actual value is floating point. The value is multiplied by 100. The unit is 10,000 cubic meters
} WaterFlowRefResult, *pWaterFlowRefResult;


typedef struct tagWaterTotalInfo
{
	int iNum;
	int iWaterLevel;
	int iWaterFlow;
	int iWaterSpeed;
	int	 iPondage;//Storage capacity 0 to 100000000. The actual value is floating point. The value is multiplied by 100. The unit is 10,000 cubic meters
}WaterTotalInfo, *pWaterTotalInfo;

#define SDK_MAX_DATA_NUM  64
typedef struct tagWaterFlowRefInfo
{
	int  iSize;
	int  iTotalCount;
	int  iPacketIndex;
	int  iCurPacketNum;
	WaterTotalInfo tInfo[SDK_MAX_DATA_NUM];
}WaterFlowRefInfo, *pWaterFlowRefInfo;

typedef struct tagVCA_GaugeInfoPoint
{
	int  iSize;
	int  iPointx;
	int  iPointy;
	int  iGaugeValue;
}VCA_GaugeInfoPoint, *pVCA_GaugeInfoPoint;

#define   MAX_GAUGEINFO_NUM 10
typedef struct tagGaugeInfo
{
	int    iSize;
	int    iSceneId; //Scene number 0~31 (default 0~15)
	int    iRuleID;  //Rule ID (reserved) 0~15 (default 0)
	int    iGaugeNo; //int	Water gauge number 0: invalid, greater than 0 is the water gauge number
	int    iGaugeAltitude;//Water gauge elevation -10000000~10000000 unit: mm
	int    iGaugeID;//0: invalid, greater than 0 is the serial number of the water gauge
	int    iGaugeType; //0-reserved 1-wide ruler, new ruler 2-narrow ruler, old ruler (pay attention to the corresponding conversion with the algorithm) 3-special water ruler, support self-calibration 4-square water ruler, support self-calibration (only for water depth algorithm ) 5-pile water gauge, support self-calibration 6-no water gauge 7-virtual water gauge 8-pile water gauge (longitudinal relay) 9-no water gauge (longitudinal relay)
	int    iReferNum;  //0~10
	VCA_GaugeInfoPoint  tPoint[MAX_GAUGEINFO_NUM];//The coordinate parameter is ten thousand ratio
	int    iGaugeValue; //Water gauge reading -10000000~10000000 unit mm
	int    iGaugeLength;//The length of the gauge (unit mm) is valid when iGaugeType=5 for the horizontal relay of the pile gauge, pay attention to the conversion, the algorithm unit is m, and it is valid for the longitudinal relay of the pile gauge, pay attention to the conversion, the unit of the algorithm is m
	int    iBlcEnable;//Backlight compensation enable 0-reserved, 1-on, 2-off
	CommonRECT tRect;//The diagonal coordinates of the rectangular area of the water ruler, the coordinates are in ten thousandths
	int	   iGaugeBaseValue; //Water gauge reference gauge reading The current water level corresponds to the real reading of this group of water gauges, range: -10000000~10000000, unit: mm (note the conversion, the algorithm unit is m)
	int    iGaugeCalibNum; //Number of water gauge calibration preset positions The number of water gauge calibration preset positions supported, range: 1~20
	int    iGaugeCalibType; //Water ruler calibration type 0-reserved 1-self-calibration 2-manual calibration 3-inclination or vertical angle calibration
	int	   iUpSwitch;	//int	Shear reading value on water gauge	range:-10000000~10000000, Unit: mm, valid when iUpSwitchEnable=1
	int    iDownSwitch;	//int	Lower cut reading value of water gauge	range:-10000000~10000000, Unit: mm, valid when iUpSwitchEnable=1
	int    iUpSwitchEnable;		//Water gauge up cut setting enable 0-reserved, 1-on, 2-off
	int    iDownSwitchEnable;	//Water gauge undercut setting enable 0-reserved, 1-on, 2-off
    int    iGaugePosId;     //When the installation number of the water gauge is iGaugeType=10 (supports different specifications), it indicates the installation number of the water gauge. 0: invalid. If greater than 0, it indicates the installation number of the water gauge being tested
    CommonRECT tRectAssist;   //Diagonal coordinates of the auxiliary area, with coordinates in tens of thousands
    CommonRECT tRectGaugeLine;   //The coordinates of the water gauge reference line are in tens of thousands of parts
    int    iGaugeMinScale;      //The minimum scale of the water gauge is only valid when the water gauge calibration type is 4-waterless, unit: cm, range: 0-20, 0 represents adaptive
    int    iGaugeCorr;      //Range of water gauge calibration values: -10000000~10000000, unit: mm, 0 indicates no calibration
}GaugeInfo, *pGaugeInfo;

#define MAX_GAUGE_NUM 64
typedef struct tagGaugeInfoEx
{
	int		   iSceneId; //Sceneid	0~31  
	int		   iRuleID;  //ruleid	0~15  
	int    	   iGaugeInfoSize;
	GaugeInfo  tGaugeInfo[MAX_GAUGE_NUM];
}GaugeInfoEx;

typedef struct tagVcaGaugeCalib
{
	int						iSceneID;
	int						iRuleID;
	int						iGaugeGroupID;  //Water gauge group number 1~20 (corresponding to iGaugeId of VCA*GAUGEINFO protocol)
	int						iGaugeCalibID;  //The serial number of each calibration preset position of the water gauge 1~20
	int						iGaugeValue;    //Video center point water gauge reading	-10000000~10000000 unit: mm
	int						iReferNum;      //Number of calibration points	0~10
	VCA_GaugeInfoPoint		tPoint[MAX_GAUGEINFO_NUM];//The coordinate parameter is ten thousand ratio
    int                     iVaild;          //Is the parameter of this calibration preset valid? 0: Valid 1: Invalid; This function is used to delete usage
}VcaGaugeCalib, *pVcaGaugeCalib;

typedef struct tagGaugeCalibQuery
{
	int				iSceneID;
	int				iRuleID;
	int				iGaugeGroupID; //Water gauge group number 1~20 (corresponding to iGaugeId of VCA*GAUGEINFO protocol)
	int				iGaugeCalibID; //The serial number of each group of calibration preset positions of the water gauge
}GaugeCalibQuery, *pGaugeCalibQuery;


typedef struct tagGaugeCalibQueryResult
{
	int						iSize;
	int						iSceneID;
	int						iRuleID;
	int						iGaugeGroupID;
	int						iGaugeCalibID;
	int						iResult;				  //Query operation result 0-no data >0 is the number of returned query results
	int						iGaugeValue;			  //Video center point water gauge reading -10000000~10000000 unit mm
	int						iReferNum;
	VCA_GaugeInfoPoint		tPoint[MAX_GAUGEINFO_NUM];//Coordinate parameters are ten thousandths
}GaugeCalibQueryResult,*pGaugeCalibQueryResult;

typedef struct tagVCASmartMove
{
	int					iSize;								
	VCARule				tRule;
	int					iTargetTypeCheck;		//0: do not distinguish 1: distinguish people 2: distinguish cars 3: distinguish people and vehicles
	int					iSensitivity;			//[0, 100]
	int					iRegionNum;
	vca_TPolygonEx		stPoints[MAX_DETECT_AREA_NUM];			//The number of vertices of the polygon area and coordinate
	int					iUserDefult;			//0 - use custom parameter 1 - use default parameter, default value is 1
	int					iAlramTime;				//The default value of [0, 100] seconds is 3, which is valid when the iusedefault value is 0
	int					iMinSize;				//[0, 100] the default value of 5 is valid when the iusedefault value is 0
	int					iMaxSize;				//[0, 100] the default value is 30, which is valid when the iusedefault value is 0
}VCASmartMove, *pVCASmartMove;


typedef struct tagSingleCutPicFeature
{
	int		iSize;
	int		iChanNo;
	int		iSceneId;		//Scene ID 1-16
	int		iCutPicEnable;	//Feature cutout enabled 0-disenable 1-enable						
	int		iCutRange;		//Cutout range 4-1/4   9-1/9  16:-1/16
	int		iSourcePic;		//Cutout choice 0: Excellent 1: First sheet 2: Second sheet
	int		iOsdEnable;		//Character overlay enablement 0-disenable 1-enable
}SingleCutPicFeature, *pSingleCutPicFeature;

typedef struct tagTrafficFillLight
{
	int		iSize;
	int		iChanNo;
	int		iOpenVal;		//0-100 Open  light threshold
	int		iCloseVal;		//0-100 Close light threshold
}TrafficFillLight, *pTrafficFillLight;

#define MAX_DEFAULT_TEMPLATE_LIST_NUM   18  
typedef struct tagDefaultTemplateList
{
    int    iSize;
    int    iType;           //Algorithm type
    int    iDaytimeDef;     //Default day template
    int    iEveningDef;     //Default nightly template
}DefaultTemplateList, *pDefaultTemplateList;


#define ITS_EBIKE_CITY_MAX_NUM	2
#define PROVINCE_TJ				0xC0000
#define CITY_GUANGXI_YULIN		0x2D0009

typedef struct tagItsEbikePlate
{
	int		iSize;
	int		iChanNo;
	int		iCodeNo;		//City code number Currently only supported 2 city
	int		iEnable;		//0- no enable, 1- enable
}ItsEbikePlate, *pItsEbikePlate;

#define MAX_COFE_NUM 20
typedef struct tagCofeInfo
{
	int     iSize;
	int     iWaterLevel;
	int     iCoef;
}CofeInfo, *pCofeInfo;

typedef struct tagVerTiCallIne
{
	int       iSize;
	int       iSceneId;
	int       iControl;
	int       iVLineId;
	int       iStartDistance;
	int       iBottomAltitude;
	int       iCoefNum;
	CofeInfo  tInfo[MAX_COFE_NUM];
	int       iResult;
}VerTiCallIne, *pVerTiCallIne;

typedef struct tagIrrifittingDisPos
{
	int       iSize;
	int       iSceneId;	//Scene number, 0-15
}IrrifittingDisPos, *pIrrifittingDisPos;

#define FITTING_COEFFICIENT_NUM	16	//The number of coefficients in the fitting formula
typedef struct tagIrrifittingDisPosResult
{
	int       iSize;
	int       iSceneId;	//Scene number, 0-31
	int		  iResult;	//0: Success 1: Data collection exceeds the range 2: Basic parameters generated by the formula are incorrect 3: Data type is missing in the collected data 4: Incorrect number of polynomials output by the formula
}IrrifittingDisPosResult, *pIrrifittingDisPosResult;

typedef struct tagIrrifittingDisPosQuery
{
	int       iSize;
	int       iSceneId;	//Scene number, 0-31
	int		  iTime;	//The time to generate the fitting formula, UTC time, in seconds
	int		  iCoefNum;	//The number of coefficients in the fitting formula,Range: 0-30
	char	  cCoefArr[FITTING_COEFFICIENT_NUM][LEN_64];	//Convert software values to double type for use
	int		  iXorY;	//Coordinate type 0-X coordinate 1-Y coordinate
	int		  iZoom;	//Variable magnification range: 0-10000 times corresponding to 0-10000 times, accuracy: 0.01
	int       iColorToGray;	//Color to Black Status 0-Day (Color) 1-Night (Black and White)
}IrrifittingDisPosQuery, *pIrrifittingDisPosQuery;

#define MAX_COEF_TOTALNUM 8 //Receive 8 identical agreements each time
typedef struct tagIrrifittingDisPosQueryArr
{
	int iSize;	//Structure size
	int iCount; //Number of data received
	IrrifittingDisPosQuery tIrrifittingCoef[MAX_COEF_TOTALNUM];
}IrrifittingDisPosQueryArr, *pIrrifittingDisPosQueryArr;

typedef struct tagIrriDisPosCollection
{
	int       iSize;
	int       iSceneId; //Scene ID 0-31
	int       iControl; //Operation type 0 Keep, 1 Add, 2 Edit, 3 Delete
	int       iDataId;	//Data serial number range: 1-500
	int       iDistance;	//Laser ranging range: 0-10000000, unit: mm 
	char	  cPointXY[LEN_32];	//Laser point coordinates (parameters are in tens of thousands: upper left corner of the screen (0:0), lower right corner (10000:10000), format is: pcPointXY="iPointX: iPointY" Example: pcPointXY="0:300" iPointX iPointY is an int type, with a size of less than 10000. When using, it is converted according to the width and height of the current main stream video)
	int       iZoom;	//Variable magnification range: 0-10000 times corresponding to 0-10000 times, accuracy: 0.01
	int       iColorToGray;	//Color to Black Status 0-Day (Color) 1-Night (Black and White)
	int       iResult;	//Operation result 0- Success 1- Exceeding maximum limit error 2- Setting parameter out of range error 3- When iControl=1 is added, the data sequence number is repeated 4- When iControl=1 is added, obtaining distance fails 5- When iControl=2 is edited or deleted, the data sequence number is not found
}IrriDisPosCollection, *pIrriDisPosCollection;

typedef struct tagIrriDisPosCollectionGet
{
	int        iSize;
	int        iSceneId;	//Scenario ID (reserved from 0 to 31)
	int        iPageNo;	    //Page number (iPageNo>=0)
	int        iPageSize;	//Number of entries per page (iPageSize>=0, maximum 20)
}IrriDisPosCollectionGet, *pIrriDisPosCollectionGet;

typedef struct tagIrriDisPosCollectionGetResult
{
	int        iSize;
	int        iSceneId;	//Scenario ID (reserved from 0 to 31)
	int        iTotal;	//Total number of entries (iTotal>=0)
	int        iPageNo;	//Page number (iPageNo>=0)
	int        iPageSize;	//Current number of pages (iPageSize>=0)
	int        iIndex;	//Number within page number (iIndex>=0)
	int        iDataId;	//Data serial number (range: 1-500)
	int        iDistance;	//Laser ranging (range: 0~10000000, unit: mm)
	char	   cPointXY[LEN_32];	//Laser point coordinates (parameters are in tens of thousands: upper left corner of the screen (0:0), lower right corner (10000:10000), format is: pcPointXY="iPointX: iPointY" Example: pcPointXY="0:300" iPointX iPointY is an int type, with a size of less than 10000. When using, it is converted according to the width and height of the current main stream video)
	int        iZoom;	//Variable magnification (range: 0-100000 corresponds to 0-1000 times, accuracy: 0.01)
	int        iColorToGray;	//Color to black state (0-day (color) 1-night (black and white))
}IrriDisPosCollectionGetResult, *pIrriDisPosCollectionGetResult;

typedef struct tagIrriDisPosCollectionGetResultArr
{
	IrriDisPosCollectionGetResult tDisPosResultArr[MAX_QUERY_PAGE_COUNT];
}IrriDisPosCollectionGetResultArr, *pIrriDisPosCollectionGetResultArr;

typedef struct tagVerTiCallIneGet
{
	int        iSize;
	int        iSceneId;	//Scene ID 0~31 Reserved
	int        iPageNo;	    //page number	iPageNo>=0
	int        iPageSize;	//int	Number of entries per page iPageSize>=0 maximum 20
	int        iVLineIdStart; //int	Query the starting sequence number of the vertical line	1~101
}VerTiCallIneGet, *pVerTiCallIneGet;

typedef struct tagVerTiCallIneResult
{
	int        iSize;
	int        iSceneId;	//int	Scene ID 0~31 Reserved
	int        iTotal;	//int	total number	iTotal>=0
	int        iPageNo;	//int	page number	iPageNo>=0
	int        iPageSize;	//int	Current page number	iPageSize>=0
	int        iIndex;	//int	serial number in page	iIndex>=0
	int        iVLineId;	//int	Vertical serial number	1~101
	int        iStartDistance;	//int	Starting point distance of vertical line Range: 0~10000000, unit: mm
	int        iBottomAltitude;	//int	Vertical line river bottom elevation Range: -10000000~10000000, unit: mm
	int        iMeasuredTime;	//int	Measured time of vertical line Time(utc)
	int        iCoefNum;	//int	The number of velocity coefficients in the vertical area	1~20
	CofeInfo   tInfo[MAX_COFE_NUM];
}VerTiCallIneResult, *pVerTiCallIneResult;

typedef struct tagVcaWaterFlow
{
	int   iSize;
	int   iSceneId;	//int	Scene number 0~31 (default 0~15)
	int   iFlowCoef;	//int	Flow coefficient range: 0~10000, after the software takes the value, divide it by 1000.0 and convert it to float
	int   iFlowSource;  //Flow source 0-Calculation of front-end water conservancy equipment (default) 1-Query artificial table data 2-Stable river channel (formula) 3-Weir water volume (formula)
	int   iWaterSlope;  //Water surface gradient coefficient	iFlowSource=2 is valid when the river is stable, and the coefficient is multiplied by 10000
	int   iRoughness;   //bed roughness coefficient	iFlowSource=2 is valid when the river is stable, and the coefficient is multiplied by 10000
	int   iWeirFlow;    //Weir coefficient coefficient	iFlowSource=2 is valid when the river is stable, and the coefficient is multiplied by 10000
}VcaWaterFlow, *pVcaWaterFlow;



typedef struct tagAliSecret
{
	int   iSize;
	char  pcPK[LEN_64]; //device pk
	char  pcPS[LEN_64];	//device ps
	char  pcDN[LEN_64];	//device DN
	char  pcDS[LEN_64];	//device DS
	int   iChannelNo;
	char  pcSN[LEN_32];	//SN string
}AliSecret,*pAliSecret;

typedef struct tagAliSecretResult
{
	int   iSize;
	int   iResult;  //set result
	int   iChannel;
}AliSecretResult,*pAliSecretResult;

//The xml protocol settings and parameters use the following structures
typedef struct tagXmlResponseStatus
{
	int iStatusCode; //status code:0=1-OK, 2-Device Busy, 3-Device Error, 4-Invalid Operation, 5-Invalid XML Format, 6-Invalid XML Content, 7-Reboot Required
	char cStatusString[LEN_64];
	char cSubStatusCode[LEN_64];
} XmlResponseStatus,* pXmlResponseStatus;

typedef struct tagXmlRegistrationCenter
{
	int		iStructSize;
	char	cServerName[LEN_32];
	char	cRegIp1[LEN_128];
	int		iRegPort1;
	char	cRegIp2[LEN_128];
	int		iRegPort2;
	char	cAccount[LEN_32];
	char	cPassword[LEN_32];
} XmlRegistrationCenter, *pXmlRegistrationCenter;

#define TIMING_MODE_RESERVED		0
#define TIMING_MODE_NTP				1		
#define TIMING_MODE_GPS				2
#define TIMING_MODE_MANUAL			3
#define TIMING_MODE_ONVIF			4
typedef struct tagXmlDeviceSystemTime
{
	int						iTimingMode;			//0-Reserved 1-NTP time calibration 2-GPS time calibration 3-Manual 4-ONVIF protocol time calibration
	NVS_FILE_TIME			tLocalTime;
	int						iTimeZoneDiffHour;		//Time difference from International Standard Time(Hour),-12 ... +13 
	int						iTimeZoneDiffMinute;	//Time difference from International Standard Time(minute),0, 30, 45
	int						iTimeZoneDiffSecond;	//Time difference from International Standard Time(seconds),0, 30, 45 
	//Daylight Saving Time parameter
	int						iDstEnable;				//DaylightSavingTime enable, 0-disable, 1-enable
	int						iDstOffsetTime;			//DaylightSavingTime Offset time,0~120 (unit:minute) 
	int						iDstStartMonth;			//Start daylight saving time: month
	int						iDstStartWeek;			//Start daylight saving time: week of month, (0:last 1:first 2:second 3:third 4:forth)
	int						iDstStartDay;			//Start daylight saving time: day Of week, sunday to saturday is 0-6
	int						iDstStartHour;			//Start daylight saving time: hour of day [0~23]
	int						iDstStopMonth;			//Stop daylight saving time: month
	int						iDstStopWeek;			//Stop daylight saving time: week of month, (0:last 1:first 2:second 3:third 4:forth)
	int						iDstStopDay;			//Stop daylight saving time: day Of week, sunday to saturday is 0-6
	int						iDstStopHour;			//Stop daylight saving time: hour of day [0~23]) 

} XmlDeviceSystemTime, *pXmlDeviceSystemTime;

//Ntp Server parameter
typedef struct tagXmlNtpServer
{
	char					cNtpServerIp[MAX_IPADDRESS_LEN];	//NTP Server IP, support ipv6
	int						iNtpServerPort;						//NTP Server Port
	int						iNtpInterval;						//NTP calibration interval, in minutes
} XmlNtpServer, *pXmlNtpServer;


#define MAX_WORDOVERLAY_POSNO  7
typedef struct tagWordOverLayPos
{
	int     iSize;
	int     iLayNo;
	int     iAlignFormat;
	int     iDistance;
}WordOverLayPos, *pWordOverLayPos;

typedef struct tagIrriServerInfo
{
	int  iSize;
	char pcIrrigationIP[LEN_32]; //Water conservancy platform server IP
	int  iIrrigationPort;       //Water conservancy platform server port
	char pcStationAddress[LEN_32];//Water conservancy platform station address
}IrriServerInfo, *pIrriServerInfo;

typedef struct tagIrrigationServerInfo
{
	int  iSize;
	IrriServerInfo tServerInfo[LEN_4];
}IrrigationServerInfo, *pIrrigationServerInfo;

typedef struct tagT4GParam
{
	int      iSize; 
	int      i3GDeviceType;   //Device Type 0, DTM-Mobile 3G; 1, EVDO- Telecom 3G; 2, WCDMA- Unicom 3G, 3, Unidentified; 4- TDD Mobile 4G; 5- Telecom 4G; 6- Unicom 4G; 7- Mobile Network
	int      iStatus;         //Online status 0, not online; 1, online; 2, dialing
	int      iIntensity;      //Signal Strength Number, corresponding meaning to be tested
	char     pcIP[LEN_16];    //Dial the IP address of ip ppp0
	char     pcStarttime[LEN_64];//Initial dialing time Time stamp when dialing started, the format is "YYYY/MM/DD HH:MM:SS"
	char     pcIMEI[LEN_32];  //IMEI (International Mobile Equipment Identity) serial number of the GSM module
	char     pcICCID[LEN_32]; //ICCID of the SIM card
}T4GParam, *pT4GParam;	

typedef struct tagPuInfo
{
	int                         iSize;
	char    					cDeviceID[LEN_64];		
	char    					cDeviceName[LEN_64];
	unsigned short    			wVspPort;
	char    					cPassword[LEN_64];
	unsigned short    			wVapPort;
}PuInfo, *pPuInfo;

#define MAX_KFK_SERVER_COUNT  32
#define MAX_KFK_CAMERA_COUNT  8
typedef struct tagCpcAreaDisplay
{
	int                         iSize;
	int    						iDevType;	//Equipment type 0:IPC,1:NVR
	int    						iDisplay;	//Display mode: 1: Display the passenger flow statistics interface 2: Exit the passenger flow statistics interface
	int    						iAreaNo ;	//current display area 0-19
}CpcAreaDisplay, *pCpcAreaDisplay;

typedef struct tagITSKfkCameraCount
{
	int     iSize;
	char    pcCameraNo[LEN_16];
	char    pcItsHostNo[LEN_16];
	char    pcSectionNo[LEN_16];
}ITS_KfkCameraCount, *pITSKfkCameraCount;

typedef struct tagItsKfkServerInfo
{
	int     iSize;
	char    pcServerIP[LEN_16];
	int     iServerPort;
}Its_KfkServerInfo, *pItsKfkServerInfo;

typedef struct tagITSKafkaCfg
{
	int					iSize;
	int                 iDockingType;
	int					iKfaUploadType;	  
	char                pcKkTopic[LEN_64];
	char                pciLLegalTopic[LEN_64];
	char                pcPointNum[LEN_64];
	int                 iCameraCount;
	ITS_KfkCameraCount  tCameraNum[MAX_KFK_CAMERA_COUNT];
	int                 iKfkServerCount;
	Its_KfkServerInfo   tServerNum[MAX_KFK_SERVER_COUNT];
	char				cKafkaUser[LEN_64];
}ITS_KafkaCfg, *pITSKafkaCfg;
#define  MAX_CPC_AREA_NUM 20
typedef struct tagCpcAreaConfig
{
	int                         iSize;
	int    						iAreaNo ;								 //current display area 0-19
	int                         iMask[LEN_32];							 //Each bit of the channel mask indicates that it is associated with the corresponding channel, 0: not associated 1: associated
	int                         iMaskCount;                              //Channel mask valid number
	int							iEnable;								 //0: Disable 1: Enable
	char						cName[LEN_64];							 //area name
	int                         iCurPeople;							     //current number of people
	int    						iMaxPeople;								 //maximum number of people allowed
	int                         iClearMode;								 //Reset method 1: Every day 2: Never
	int							iHour;									 //clear hours 0-23
	int							iMinute;								 //clear minutes 0-59

}CpcAreaConfig, *pCpcAreaConfig;

typedef struct tagCpcAreaStatus
{
	int        iSize;
	int        iAreaNo;	//area number	0~19 
}CpcAreaStatus, *pCpcAreaStatus;

typedef struct tagCpcAreaStatusResult
{
	int							iSize;
	int							iAreaNo;								 //area number	0~19 
	char						cName[LEN_64];							 //area name
	int                         iCurPeople;							     //current number of people
	int    						iMaxPeople;								 //maximum number of people allowed
	int                         iStartTime;								 //The start time of this statistic, the number of seconds from 0:00 on January 1, 1970 to the start of this statistic

}CpcAreaStatusResult, *pCpcAreaStatusResult;

typedef struct tagCpcAreaManualClear
{
	int			iSize;
	int			iAreaNo;	//area number	0~19 
}CpcAreaManualClear, *pCpcAreaManualClear;

typedef struct tagCpcAreaManualClearResult
{
	int			iSize; 
	int			iResult;	//0: success 1: failure
}CpcAreaManualClearResult, *pCpcAreaManualClearResult;

#define MAX_BAN_TIME_COUNT		4
typedef struct tagVcaInquiryTimeout
{
	int					iSize; 
	int					iDevType;											//0-IPC, 1-NVR
	int					iRuleID;											//rule Id, 0~7
	int					iSceneId;											//scene Id,0~15
	int					iValid;
	int					iDisplayRule;
	int					iDisplayStat;
	int					iDisplayTarget;
	int					iMiniSize;
	int					iMaxSize;
	int					iSensitivity;
	int					iInquiryTime;
	int					iLeaveTime;
	int					iBantimeNum;
	DayScheduleTime		tBanTime[MAX_BAN_TIME_COUNT];
	int					iDetectRegionNum;
	vca_TPolygonEx		tDetectRegions[MAX_AREA_COUNT];	
	int					iInvalidRegionNum;
	vca_TPolygonEx		tInvalidRegions[MAX_AREA_COUNT];
}VcaInquiryTimeout, *pVcaInquiryTimeout;

typedef struct tagCommonAlarmNotify
{
	int			iSize;
	int			iChanNo;
	int			iState;				//Alarm status 1-alarm, 0-alarm elimination; When the alarm type is 6 or 9 VCA , is alarm index, and the alarm status get by NetClient_ VCAGetAlarmInfo interface

	int			iAddlPara1;			//iAlarmType=1, Port alarm subtype 0: Common port alarm 1: Button alarm
									//iType=20, 0 - comparison success; 1 - Strangers
									//iType=21, representing NVR intelligent analysis list
									//iType=24, indicating the scene number
									//iType=25, indicating sensor type 0: laser rain gauge 1: radar water level gauge 2: battery sensor 3: current meter 4: LED screen 5: Beidou module 
									//iType=10001, alarm subtype 0: top punching fault 1: squatting fault 2: elevator abnormal emergency stop 3: elevator overspeed
											//4: elevator stop outside the door area 5: door will not open after arriving at the station 6: Elevator shaking
											//7: Open the door and walk 8: Trapped 9: Active alarm 10: Sensor fault 11: Electric vehicle entering the elevator 12: Falling 13: Safety circuit alarm 14: Video occlusion alarm 15: Alarm for not closing the door
									//iType=38, 1 - License plate comparison succeeded; 2 - Strange license plate
									//When iAlarmType is video loss alarm (sdk  alarm type 2, network protocol alarm type 0), 
											//it represents alarm subtypes: 1- abnormal connection 2- abnormal stream 3- decoding 4- audio loss 5- abnormal input signal
									//iAlarmType=8(ALARM_EXCEPTION),representing abnormal alarm subtypesEXCEPTION_TYPE_DISK_FULL ~ EXCEPTION_TYPE_EVAP_SUDDEN_CHANGE

	int			iAddlPara2;			//iType=20/21, representing the database ID of the face recognition base image
									//iType=38&iParam1=1, represents the license plate library ID
									//iAlarmType=8(ALARM_EXCEPTION),represents device types: 0-reserved, 1-IPC, 2-NVR

	int			iAddlPara3;			//iType=21, represents nvr intelligent analysis list
									//iAlarmType=8(ALARM_EXCEPTION),channel number: 0~n-1, 0x7fffffff represents the device itself

	int			iAddlPara4;			//iType=20, represents the face track id

	char		cAlarmTime[LEN_32];	//Alarm time, format, for example: 2011090120101056 represents Monday, November 9, 2020 20:10

	char		cAddlPara5[LEN_32];	//iType=20, represents the time of capturing the face image
									//iType=27(Illegal IP login), identify the peer IP that is trying to log in
									//iType=38, representing the time of capturing the license plate image
									//iType=21, Represent the frequency statistics group number and frequency count. Separate with commas in the middle. For example: 1,10
}CommonAlarmNotify,*pCommonAlarmNotify;

typedef struct tagTdServerSysParam
{
	int					iSize;
	char				cSystemUuid[LEN_64];
	char				cBaseboardSerialNumber[LEN_64];
}TdServerSysParam,*pTdServerSysParam;

typedef struct tagWhiteLightContrl
{
	int					iBufSize;			
	int					iContrlType;						
	unsigned short		u16BegainHour;
	unsigned short		u16BegainMinute;
	unsigned short		u16EndHour;
	unsigned short		u16EndMinute;
	int					iLightValue;
	int					iLightValue2;
	int					iLightValue3;
	int					iLightID; //0:Light group 1; 1:Light group2
}WhiteLightContrl,*pWhiteLightContrl;

typedef struct tagTrafficViolationPara
{
	int				iSize;
	int				iChanNo;
	int				iCallSensitivity;
	int				iNoSeatBeltSensitivity;		
}TrafficViolationPara, *pTrafficViolationPara;

typedef struct tagWstAbleUseMode
{
	int        iSize;         //structure size
	int        iSceneId;      //int	Scene ID 0~31 Reserved
	int        iUseMode;      //Working mode when in use	0-automatic 1-manual on 2-manual off 3-timed
	int        iStartHour;    //Timing use start time	Unit: Hour Range: 0-23 iMode=3 timing mode is valid
	int        iStartMin;     //Timed use start minutes	Unit: Minute Range: 0-59 iMode=3 timing mode is valid
	int        iStopHour;     //Timing use end time	Unit: Hour Range: 0-23 iMode=3timing mode is valid
	int        iStopMin;      //Timed use end minutes	Unit: Minute Range: 0-59 iMode=3timing mode is valid
	int        iDetectTimeOut;//detection timeout	Unit: Second Range: 1-7200 iMode=0 automatic mode is valid
	int        iTableOption;  //Flow meter source selection 0 - Use automatic flow meter 1 - Use manual flow meter
	int        iLowThreshold; //Low Water Level Lookup Table Threshold	Valid when iUseMode=4, range: -10000000~10000000, unit: millimeter (mm)
    int        iWindThreshold; //There is a threshold for checking the table, which is valid when iUseMode=5, range: 0-1000, unit: meters per second (m/s). After dividing the software value by 10, convert it to a float
}WstAbleUseMode, *pWstAbleUseMode;

typedef struct tagWsTableAutoGen
{
	int        iSize;
	int        iSceneId;       //Scene ID 0~31 Reserved
	int        iAutoUpdate;    //Automatically update flow meter 0-stop updating 1-start updating
	int        iWaterLevelMax; //Maximum value of water level, Range: -10000000~10000000, unit: millimeter (mm)
	int        iWaterLevelMin; //Minimum value of water level,	Range: -10000000~10000000, unit: millimeter (mm)
	int        iStartHour;    //Spawn start time Unit: Hour Range: 0-23
	int        iStartMin;     //Spawn start minutes Unit: minutes Range: 0-59
	int        iStopHour;     //Generation End Time Unit: Hour Range: 0-23
	int        iStopMin;      //Generation End Minute Unit: Minute Range: 0-59
}WsTableAutoGen, *pWsTableAutoGen;

typedef struct tagWsTableQuery
{
	int   iSize;
	int   iSceneId;		//Scene ID 0~31 Reserved
	int   iPageNo;		//page number	iPageNo>=0
	int   iPageSize;	//Number of items per page	iPageSize>=0 Maximum 20
	int   iVlineArea;	//Vertical line area number 0: represents all vertical line areas 1~100: vertical line area index
	int   iWaterLevelStart;	//The initial value of the water level interval, Range: -10000000~10000000, unit: mm
	int   iWaterLevelStop;	//End value of water level interval, Range: -10000000~10000000, unit: mm
}WsTableQuery, *pWsTableQuery;

typedef struct tagWstableContent
{
	int      iSize;
	int      iPageIndex;	//The serial number of the data in the current page	iIndex>=0
	int	     iNum;	        //The unique index number of the data in the current page	1-50000
	int	     iVlineArea;	//The vertical line area number of the data in the current page	1~100:Vertical line area index 
	int	     iWaterLevel;	//The water level value of the data in the current page	-10000000~10000000,Unit millimeter (mm)
	int	     iWaterSpeed;	//The water velocity value of the data in the current page	0~30000,Unit: mm/s (mm/s)
	int	     iWaterFlow;	//The water flow value of the data in the current page	0~100000000,Unit cubic decimeter/second (dm^3/s)
}WstableContent, *pWstableContent;

typedef struct tagWsTableQueryResult
{
	int      iSize;
	int      iSceneId;		//Scene ID 0~31 Reserved
	int	     iTotal;		//total number	iTotal>=0
	int	     iPageNo;		//page number	iPageNo>=0
	int	     iPageSize;		//Current page number	iPageSize>=0
	int	     iPagePktNum;	//The number of data in this package on the current page	iPagePktNum >= 0
	WstableContent  tWsTableContent[LEN_20];//Data content up to 20;
}WsTableQueryResult, *pWsTableQueryResult;


typedef struct tagWsTableOpt
{
	int      iSize;
	int      iSceneId;		//Scene ID 0~31 Reserved
	int  	 iControl;		//Operation type 0 keep, 1 add, 2 edit, 3 delete
	int  	 iNum;		//unique index number	1-50000
	int 	 iVlineArea;		//Vertical line area 1~100: Vertical line area index
	int  	 iWaterLevel;		//Water level value -10000000~10000000, unit millimeter (mm)
	int      iWaterSpeed;		//Water flow rate 0~30000, unit: mm/s
	int  	 iWaterFlow;		//Water flow value 0~100000000, unit cubic decimeter/second (dm^3/s)
}WsTableOpt, *pWsTableOpt;


typedef struct tagWsTableOptResult
{
	int      iSize;
	int      iSceneId;		//Scene ID 0~31 Reserved
	int  	 iControl;		//Operation type 0 keep, 1 add, 2 edit, 3 delete
	int  	 iNum;		//unique index number	1-50000
	int 	 iVlineArea;		//Vertical line area 1~100: Vertical line area index
	int  	 iWaterLevel;		//Water level value -10000000~10000000, unit millimeter (mm)
	int      iWaterSpeed;		//Water flow rate 0~30000, unit: mm/s
	int  	 iWaterFlow;		//Water flow value 0~100000000, unit cubic decimeter/second (dm^3/s)
	int      iResult;		//Operation result 0-success 1-exceeding the maximum number limit error 2-setting parameter out of range error
}WsTableOptResult, *pWsTableOptResult;


typedef struct tagWaterLevelFlowQuery
{
	int      iSize;
	int      iSceneId;		//Scene ID 0~31 Reserved
	int   	 iPageNo;		//page number	iPageNo>=0
	int  	 iPageSize;		//Number of entries per page iPageSize>=0 maximum 20
	int  	 iWaterLevelStart;		//The initial value of the water level interval Range: -10000000~10000000, unit: mm
	int  	 iWaterLevelStop;		//End value of water level interval Range: -10000000~10000000, unit: mm
}WaterLevelFlowQuery, *pWaterLevelFlowQuery;

typedef struct tagWaterFlowContent
{
	int      iSize;
	int      iPageIndex;	//The serial number of the data in the current page	iIndex>=0
	int	     iNum;	        //The unique index number of the data in the current page	1-1000
	int	     iWaterLevel;	//The water level value of the data in the current page -10000000~10000000, the unit is millimeter (mm)
	int	     iWaterSpeed;	//The flow velocity value of the data in the current page 0~30000, unit: mm/s
	int	     iWaterFlow;	//The flow value of the data in the current page is 0~100000000, the unit is cubic decimeter/second (dm^3/s)
    int      iPondage;      //The water storage capacity of the current page data is 0~100000000, and the actual value is a floating point type. When taking a value, multiply it by 100, and the unit is 10000 cubic meters (10000m3). For example, 12345 represents the actual value of 1234500 cubic meters
}WaterFlowContent, *pWaterFlowContent;

typedef struct tagWaterLevelFlowQueryResult
{
	int      iSize;
	int      iSceneId;		//Scene ID 0~31 Reserved
	int	     iTotal;		//total number	iTotal>=0
	int 	 iPageNo;		//page number	iPageNo>=0
	int 	 iPageSize;		//Current page number	iPageSize>=0
	int 	 iPagePktNum;   //The number of data in this package on the current page(N)	iPagePktNum >= 0
	WaterFlowContent  tContent[LEN_20];
}WaterLevelFlowQueryResult, *pWaterLevelFlowQueryResult;


#define DATA_FROM_RADAR		0
#define DATA_FROM_ALGO		1
#define MAX_DATA_SOURCE		2
typedef struct tagIrriGationRecord
{
	int                  iSize;
	int                  iType;		     //Record classification Refer to the type of information reported by water conservancy
	unsigned long long   iSeqStart;		//Query start sequence number	iSeqStart>0
	unsigned long long 	 iSeqStop;		//Query end sequence number	iSeqStop>0
	int 	             iPageNo;		//current page number	iPageNo>=0
	int 	             iPageSize;		//Number of entries per page iPageSize>=0 maximum 20
	int                  iQueryType;    //Query condition type 0-query by serial number segment 1-query by time segment
	NVS_FILE_TIME        tStartTime;    //Starting time
	NVS_FILE_TIME        tEndTime;		//End Time
}IrriGationRecord, *pIrriGationRecord;

typedef struct tagIrriGationRecordEx
{
	int                  iSize;
	int                  iType;		     //Record classification Refer to the type of information reported by water conservancy
	unsigned long long   iSeqStart;		//Query start sequence number	iSeqStart>0
	unsigned long long 	 iSeqStop;		//Query end sequence number	iSeqStop>0
	int 	             iPageNo;		//current page number	iPageNo>=0
	int 	             iPageSize;		//Number of entries per page iPageSize>=0 maximum 20
	int                  iQueryType;    //Query condition type 0-query by serial number segment 1-query by time segment
	int                  iStartTime;    //Starting time
	int                  iEndTime;		//End Time
}IrriGationRecordEx, *pIrriGationRecordEx;

typedef struct tagIrriGationRecordResult
{
	int                  iSize;
	int                  iType;		     //Record classification Refer to the type of information reported by water conservancy
	unsigned long long   iSeqStart;		//Query start sequence number	iSeqStart>0
	unsigned long long 	 iSeqStop;		//Query end sequence number	iSeqStop>0
	int 	             iPageNo;		//current page number	iPageNo>=0
	int 	             iPageSize;		//Number of entries per page iPageSize>=0 maximum 20
	unsigned long long   iTotal;	//total number	iTotal>=0
	int                  iResult;	//search result	0-success 1-exceeding the maximum number limit error 2-reading and writing error
	int                  iMaxSeqNo;//Maximum sequence number for this type of record
}IrriGationRecordResult, *pIrriGationRecordResult;

//Execute cmd command remotely
typedef struct tagRemoteCmdShell
{
	int       iSize;            //structure size
	char      cCmdString[LEN_128];  //command string
	int       iRetLimit;        //	Execution result limit
}RemoteCmdShell, *pRemoteCmdShellCmdShell;

//Remote execution of Cmd command results
typedef struct tagRemoteCmdShellResult
{
	int      iSize;             //structure size
	int      iIndex;            //Receipt number; 
	char     cResultString[LEN_512];//Receipt string, max 512
}RemoteCmdShellResult, *pRemoteCmdShellResult;

//set barcode
typedef struct tagBarCode
{
    char			cBarCode[LEN_64];			//barcode
    char            cAliSn[LEN_64];             //Alibaba Cloud SN
} BarCode, *pBarCode;

//http push parameters / push test command
typedef struct tagHttpPicStream
{
	int				iSize;
	char			cIPAdress[256];
	char			cURL[256];
	char            cUserName[64];
	char			cPassWord[64];
	int				iPort;
}HttpPicStream,*pHttpPicStream;

//http push parameters / push test command
typedef struct HttpPicStreamEx
{
	int				iSize;
	char			cIPAdress[256];
	char			cURL[256];
	char            cUserName[64];
	char			cPassWord[64];
	int				iPort;
	int				iProtocalType; // 0:http,1:https
}HttpPicStreamEx,*pHttpPicStreamEx; //Expand this if you push the map to test the protocol extension in the future

#define MAX_HTTP_SERVER_NUM 32

typedef struct tagHttpPicStreamParam
{
	int				iServerNum;
	HttpPicStream	tHttpPicStream[MAX_HTTP_SERVER_NUM];
	int				iProtocolType[MAX_HTTP_SERVER_NUM]; //0:http;1:https
}HttpPicStreamParam,*pHttpPicStreamParam;

//Push image test command reply
typedef struct tagHttpPicTestResult
{
	int      iSize;				     //structure size
	int      iResult;                //result
}HttpPicTestResult, *pHttpPicTestResult;

#define MAX_CHECK_RULE_REGION_NUM 8
//Indoor Electric Vehicle Detection
typedef struct tagVCAIndoorEBike
{
	int                 iSize;
	int					iDevType;								//0-IPC,1-NVR
	VCARule				tRule;
	int                 iDisplayRule;                           //0-hide 1-show
	int					iDisplayTarget;                         //0-hide 1-show
	int					iMaxSize;								//[0-100] 25
	int					iMinSize;								//[0-100] 8
	int					iSensitivity;							//[0-100] 50
	int					iAlarmTime;								//[2-3600] 2s
	int                 iRegionNum;								//[0-8]
	vca_TPolygon        tPolygon[MAX_CHECK_RULE_REGION_NUM];			//The number of vertices of the polygon area and coordinate 
}VCAIndoorEBike, *pVCAIndoorEBike;

#define RET_GAT1400_STATUS_RESERVED         0
#define RET_GAT1400_STATUS_ONLINE           1

typedef struct tagGat1400StatusResult
{
    int		iSize;  //[IN]structure size
    int     iResult; //[OUT] RET_GAT1400_STATUS_RESERVED: reserved RET_GAT1400_STATUS_ONLINE:Online Other :Other is not online
}Gat1400StatusResult, *pGat1400StatusResult;

#define MAX_GAT1400_CHANNEL_COUNT 32
typedef struct tagGat1400Para
{
    int        iSize;               //structure size
    int        iChannelNo;          //channel number
    int        iEnable;		        //Whether to enable 0 not enable, enable
    char       cIpAddress[LEN_256];//ip address no more than bytes
    int        iPort;               //server port	1-65535
    char       cDeviceID[LEN_256]; //device ID
    char       cUserName[LEN_128]; //account name
    char       cPassWord[LEN_128]; //password
    int        iHeartBeatInterval;  //heartbeat interval,unit second,Range 0~255 seconds
    int        iHeartBeatTimes; 		    //Heart rate range 0~255
    char       cPlaceCode[LEN_64]; //Administrative code
    int        iLongitude;  		//Longitude Range -36000 corresponds to -180~+180, accurate to .01 (-E +W)
    int        iLatitude;           //Latitude Range -18000 corresponds to -90~+90, accurate to .01 (-S +N)
    int        iTimingEnable;		//Enable school time 0 is closed, open
    int        iRetryTimes;         //Number of retransmissions Range0~3
    int        iRetryInterval;      //Retransmission interval in seconds, ranging from 0 to 5 seconds
    int        iTimingInterval;     //Time interval between school time in seconds, range 0-3600
    int        iConfFileNo;         //Profile Number Range 0-100
    int        iChannelCount;       //Number of channels Set the number of supported channels n n does not exceed 32
    int        iChannelNoArr[MAX_GAT1400_CHANNEL_COUNT]; //The first channel number 0 (channel number value 0~n-1)
    char 	   cChannelNumberArr[MAX_GAT1400_CHANNEL_COUNT][LEN_64]; //array of channel numbers
}Gat1400Para, *pGat1400Para;

typedef struct tagDevRealTimeParam
{
	 int       iChannelNo;          //channel number
	 int	   iVoltageValue;       //The voltage value network transmits the device voltage value*10. Actual voltage value = iVoltageValue/10, the unit is V (volts)
	 int       iQuantityper;        //Percentage of remaining battery, the actual value divided by 10
	 int       iDeviceStatus;       //Device power state 0: normal state, 1: low power state
}DevRealTimeParam, *pDevRealTimeParam;

typedef struct tagVCALeaveDetectEx
{
	VCARule				tRule;
	vca_TDisplayParam   tDisplayParam;
	int					iLeaveAlarmTime;			// off-duty alarm time, 60 ~ 3600, in seconds, the default: 120S
	int					iRuturnClearAlarmTime;		// back to the police alarm time, 10 to 300, in seconds Default: 15S
	int					iDutyNum;					// [1,2] default1
	int					iMinSize;					// [1, 50] default 3
	int					iMaxSize;					// [5, 100] default 15
	int					iSensitivity;				// [0, 5] default 2	
	int					iDisplayTarget;             // 0-hide 1-show
	int					iAreaNum;					// Total number of rule fields, 1 ~ 4
	vca_TPolygon		tPolygon[MAX_RULE_REGION_NUM];	//	2~8. If the number of points is equal to 2 it is a rectangle
	
}VCALeaveDetectEx, *pVCALeaveDetectEx;

typedef struct tagVcaRuleEvent15
{
	int iSize;
	int iChannelNo;
	int iSceneId;
	int iRuleId;
	int iDetDisturbFlag;
}VcaRuleEvent15,*pVcaRuleEvent15;

typedef struct tagCommonProgress
{
	int iSize;
	int iType;/*16-Call the water conservancy algorithm to detect the preset position*/
}CommonProgress, *pCommonProgress;

typedef struct tagCommonProgressResult
{
	int iSize;
	int iType;/*11-Scene switching, 16-calling the water conservancy algorithm to detect the preset position*/
	int iStatus;//progress status
	int iPro;//progress value
}CommonProgressResult, *pCommonProgressResult;

typedef struct
{
    int iDiskNo;                        // disk No.
    int iFullFlag;                       // 0:not full, 1:full
}NVS_DISKINFOFIELD, *PNVS_DISKINFOFIELD;

#define DISK_NUM_MAX	100
typedef struct
{
    int iSize;
    int iDiskNum;                       // disk count
    int iParamNum;                      // param count
    NVS_DISKINFOFIELD stDiskInfos[DISK_NUM_MAX];    // 
}NVS_DISKINFOEX, *PNVS_DISKINFOEX;


#define PARAM_TYPE_RESERVED 0
#define PARAM_TYPE_INPUT    1
#define PARAM_TYPE_OUTPUT   2

typedef struct tagWIEGAND
{
    int				iSize;
    int             iChannelNo; //channel number
    int				iType;       //Parameter type 0-reserved, 1-input, 2-output
    int				iParam;     //Parameters When iType = 1: 0-off, 1-on When iType =2: 0-off, 1- Wiegand26, 2-Wiegand34
    int             iOutData;   //Wiegand output data content 0-reserved, 1-number, 2-card number
}WIEGAND, *pWIEGAND;

typedef struct tagEntranceGuardInfo
{
    int             iSize;
    int             iChannelNo;             //channel number
    int             iInfoType;              //Reporting information type: 0-reservation, 1-house number, 2-owner's mobile phone number
    char            cInfoData[LEN_64];      //report content
    char            cDeviceSN[LEN_64];      //Device SN

}EntranceGuardInfo, *pEntranceGuardInfo;

typedef struct tagTalkRequest
{
    int             iSize;
    int             iChannelNo;             //channel number
    char            cDeviceSN[LEN_64];      //Device SN

}TalkRequest, *pTalkRequest, TalkStop, *pTalkStop;

typedef struct tagTalkCoder {
    int iSize;
    int iAudioEncode;       //1 G711A,2 G711U,22 AAC
    int iSampleRate;        //The value of the actual sampling rate, such as 8000, 16000, 32000
} TalkCoder, *pTalkCoder;

#define MAX_DEVLOWPOWER_DAYSCHEDULE_COUNT		4

typedef struct _tagDayScheduleTimeEx
{
	int  				iStartHour;
	int  				iStartMin;
	int  				iStopHour;
	int  				iStopMin;		
} DayScheduleTimeEx, *PDayScheduleTimeEx;

typedef struct tagDeviceLowPower{
	int					iSize;
	int					iEnable;					//0 - not enabled, 1 - enabled
	DayScheduleTimeEx	tDevLowPowerSchedule[MAX_WEEK_DAYS][MAX_DEVLOWPOWER_DAYSCHEDULE_COUNT];//0-6:Monday-Sunday
}DeviceLowPower, *pDeviceLowPower;

typedef struct tagLENPARA
{
	int				iSize;
	int             iChannelNo;				//channel number
	int				iFocusOffsetValue;		//Focus compensation value 1000~21000
	int				iSceneID;				//[in]Scene ID 0-15
}LENPARA, *pLENPARA;

typedef struct tagItsChnLaneExParam
{
	int             iChannelNo;				//[in]channel number
	int				iSceneID;				//[in]Scene ID 0-15
	int				iLaneNumber;			//[in]Lane number0-3
	int             iChannelSnapDirection;	//[out]Lane capture direction 0-two-way, 1-up, 2-down
}ItsChnLaneExParam, *pItsChnLaneExParam;


typedef struct tagNasTest
{
	int			iDiskNo;			//Disk number
	int			iNasType;			//Network Attached Storage Type 1:NFS, 2:CIFS, 3:FTP, 4:HTTP
	char		pcIP[LEN_256];		//ip address
	int			iPort;				//port
	char		pcMapPath[LEN_256];	//map path
	char		pcUserName[LEN_128];//user name
	char		pcPassWord[LEN_128];//password
}NasTest, *pNasTest;


typedef struct tagNasTestResult
{
	int			iDiskNo;		//Disk number
	int			iNasType;		//Network Attached Storage Type 1:NFS, 2:CIFS, 3:FTP, 4:HTTP
	int			iResult;		//Test result 0 success; others fail
}NasTestResult, *pNasTestResult;

typedef struct tagItsDriveaWayLinkLight
{
	int				iChannelNo;
	int				iSceneId;				//Scene ID:0-15
	int				iLinkType;				//Linkage type: 0: laser, 1: white light
	int				iLinkEnable;			//0: enable, 1: disable
	int				iPlayType;				//Lighting mode 0: always on 1: flashing
	int				iPlayFrequency;			//Lighting frequency When the lighting mode is flashing, it means the flashing frequency 1~5s optional Others are meaningless
	int				iContinuedTime;			//duration  10S-300S
}ItsDriWayLinLight,*pItsDriWayLinLight;

typedef struct tagAudioChannel
{
	char pcChannel[LEN_32];					//Channel ID 32 bytes, excluding \0
	int  iConnectType;						//Connection method 0-reserved 1-tcp 2-udp
	int  iPlatId;							//Platform Number 0-Platform 1,1-Platform 2
}AudioChannel,*pAudioChannel;

typedef struct tagRtpServerInfo
{
	int		iStreamTyp;			//Stream type 1- main stream; 2- secondary stream; 3- triple stream When iMulticastType=2, it is invalid
	int		iEnable;			//Whether to enable 1-enable 0-disable; each code stream type corresponds to an enable control When iMulticastType=2, it is invalid
	char	pcVideoAddress[LEN_64];		//Video server address The maximum length is 64 bytes (ipv6 is supported), excluding \0 When iMulticastType=2, it represents the TS server address
	int		iVideoPort;					//Video server port 70-65535 When iMulticastType=2, it represents the TS server port
	int		iVideoTTL;			//Video keep-alive time Value range 1--128 When iMulticastType=2, invalid
	char	pcAudioAddress[LEN_64];		//Audio server address The maximum length is 64 bytes (ipv6 is supported), excluding \0 When iMulticastType=2, it is invalid
	int		iAudioPort;			//Audio server port 70-65535 When iMulticastType=2, invalid
	int		iAudioTTL;			//Audio keep-alive time Value range 1--128 When iMulticastType=2, invalid
	char	pcMetadataAddress[LEN_64];	 //Medatdata server address The maximum length is 64 bytes (ipv6 is supported), excluding \0 When iMulticastType=2, it is invalid
	int		iMetadataPort;	//Medatdata server port 70-65535 When iMulticastType=2, invalid
	int		iMetadataTTL;	//Medatdata keep-alive time Value range 1--128 When iMulticastType=2, invalid
	int		iMulticastType;	//Multicast type 0-RTP (renamed as RTSP), 1-SRTP, 2-TS 0-RTP (renamed as RTSP), 1-SRTP, 2-TS
}RtpServerInfo, *pRtpServerInfo;


typedef struct tagWaterDetectPos
{
	int			iSceneID;			//Scene ID	0~31  (Use 0~15 by default)
	int			iRuleID;			//Rule ID (reserved) 0~15 (default 0)
	int			iPosType;			//Detection area type 0-water level detection
	int			iOperationType;		//Operation type 1-Set detection area 2-Recall detection area 3-Delete detection area
	int			iGroundID;			//Detection area group number 0-reserved 1~20 is the group number
	int			iPosID;				//Detection preset number "Range: 0~32
}WaterDetectPos, *pWaterDetectPos;

typedef struct tagWaterDetectPosResult
{
	int			iSceneID;			//Scene ID	0~31  (Use 0~15 by default)
	int			iRuleID;			//Rule ID (reserved) 0~15 (default 0)
	int			iPosType;			//Detection area type 0-water level detection
	int			iOperationType;		//Operation type 1-Set detection area 2-Recall detection area 3-Delete detection area
	int			iGroundID;			//Detection area group number 0-reserved 1~20 is the group number
	int			iPosID;				//Detection preset number "Range: 0~32
	int			iResult;			//Setting result "0-success, non-0 means failure 1-PTZ acquisition failure 2-setting the current angle of the detection area is unreasonable 3-indicating the failure to call the detection area 4-indicating the failure to delete the detection area 5-indicating the failure to obtain the inclinometer angle
	int			iPtzP;				//Dome camera horizontal angle p*1000
	int			iPtzT;				//Dome vertical angle t*1000
	int			iPtzZ;				//Lens zoom ratio z*1000
	int			iAngleValue;		//Inclinometer angle, the inclinometer angle is multiplied by 10000, the unit is degree, the actual range is 0-360
}WaterDetectPosResult, *pWaterDetectPosResult;


#define IRRIGATION_PLAT_SL206   0 
#define IRRIGATION_PLAT_SL651   1
#define IRRIGATION_PLAT_SCSW    2
#define IRRIGATION_PLAT_GZ_RTU  3
#define IRRIGATION_PLAT_GDXSD   4
#define IRRIGATION_PLAT_ZJSH	5
#define IRRIGATION_PLAT_ZJYR	6
#define IRRIGATION_PLAT_DFSW	7
#define IRRIGATION_PLAT_MAX     8

#define IRRIGATION_SERVERNUM_MAX 4

typedef struct tagIrriServerInfoEx
{
	int				iSerType;					//The docking platform server type	0-Reserved 1-Statute SL651 2-Sichuan Hydrology 3-Docking Guizhou RTU 4-Guangdong Small Hydropower
	int				iSerNum;					//Total number of docking platform servers	Support the number of water conservancy docking platforms, up to 4
	int				iSerIndex;					//The docking platform server number	0~3
	char			pcServerIP[LEN_128];		//Connect to the IP address of the platform server	No more than 128 bytes
	int				iServerPort;				//The port that connects to the platform server	 range 1-65535
	char			pcStationCode[LEN_16];		//The telemetry station code that connects to the platform server	Less than 16 bytes When iSerType=1 is the station address, when iSerType=2, it is the telemetry station code, and when iSerType=4, it is the bucket name.
	char			pcCenterAddr[LEN_16];		//The address of the central station that connects to the platform server	Less than 16 bytes, when iSerType=1 is the central station address When iSerType=3 is the user name of the docking Guizhou RTU When iSerType=4 is the docking platform device ID
	char			pcCenterPassword[LEN_16];	//The password of the central station connected to the platform server	Less than 16 bytes, when iSerType=1 is the central station password When iSerType=3 is the password for docking Guizhou RTU When iSerType=4 is the power station code
	char			pcServerInfo1[LEN_64];		//Docking platform information 1		Less than 64 bytes, when iSerType=4 encodes the monitoring point
	char			pcServerInfo2[LEN_64];		//Docking platform information 2		Less than 64 bytes, when iSerType=4 is the test method: 0 - reserved 1 - discharge gate 2 - discharge pipe 3 - discharge nullah
	char			pcServerInfo3[LEN_64];		//Docking platform information 3		Less than 64 bytes, when iSerType=4, it is the Data Platform KEY_ID Access Key ID (Access Key ID)
	char			pcServerInfo4[LEN_64];		//Docking platform information 4		Less than 64 bytes, when iSerType=4 is the image parameter reported on the storage platform, for example: "1,60", which means that the image is captured and reported every 60 seconds after the opening interval
	char			pcServerInfo5[LEN_64];		//Docking platform information 5		Less than 64 bytes, if iSerType=4 is the recording parameter reported on the storage platform, for example: "1,3600", it means that the video report time is 30 seconds every 3600 seconds
	char			pcServerInfo6[LEN_64];		//Docking platform information 6		Less than 64 bytes, when iSerType=4 is the storage platform port
	char			pcServerInfo7[LEN_128];		//Docking platform information 7		Less than 128 bytes, when iSerType=4 is the storage platform IP
	char			pcServerInfo8[LEN_128];		//Docking platform information 8		Less than 128 bytes, when iSerType=4 for the storage platform access KEY (Access Key)
	char			pcServerInfo9[LEN_128];		//Docking platform information 9		Less than 128 bytes, when iSerType=4 is the data platform encryption KEY (Secret Access Key)
    char			pcServerInfo10[LEN_128];	//Docking platform information 10       Less than 128 bytes, when iSerType=1, it indicates the network transmission protocol for images or data reported by the platform. 0-reserved, 1-tcp, 2-udp

}IrriServerInfoEx, *pIrriServerInfoEx;

#define IRRIGATION_PARAM_NUM_MAX 50
typedef struct tagIrriServerInfoV2
{
	int				iPlatformType;			//Water conservancy docking platform type 0- Specification SZY206 (reserved) 1- Specification SL651 (reserved) 2- Sichuan hydrology (reserved) 3- Connection to Guizhou RTU (reserved) 4- Guangdong small hydropower (reserved) 5- Zhejiang mountain flood
	int				iDataSum;				//The total number of parameters supporting the water conservancy docking platform, up to 50
	int				iDataType;				//Parameter types of water conservancy docking platform
	char			cParamPart1[LEN_256];	//Parameters of Water Resources Docking Platform Part 1
	char			cParamPart2[LEN_256];	//Parameters of Water Resources Docking Platform Part 2
	char			cParamPart3[LEN_256];	//Parameters of Water Resources Docking Platform Part 3
	char			cParamPart4[LEN_256];	//Parameters of Water Resources Docking Platform Part 4
	char			cParamPart5[LEN_256];	//Parameters of Water Resources Docking Platform Part 5
}IrriServerInfoV2, *pIrriServerInfoV2;
	
typedef struct tagIrriUpLoadParam
{
	int			iPlatFormType;		//Water conservancy docking platform type 0-protocol SZY206 1-protocol SL651 2-Sichuan hydrology 3-docking Guizhou RTU 4-Guangdong small hydropower
	int			iMajorType;			//Main type of water conservancy information report
	int			iMinorType;			//Subtype of water conservancy information report
	int			iEnable;			//Report data enable 0: Disable 1: Enable
	int			iInterval;			//Report data interval 60-86400 seconds
}IrriUpLoadParam, *pIrriUpLoadParam;

typedef struct tagIrriClientQuery
{		
	int					iType;				//Record classification Refer to the type of information reported by water conservancy
	int					iQueryType;			//Query condition type 0-query by serial number segment 1-query by time segment
	unsigned long long	iSeqStart;			//The query start sequence number is valid when iSeqStart>0, iQueryType=0
	unsigned long long	iSeqStop;			//The query end sequence number is valid when iSeqStop>0, iQueryType=0
	NVS_FILE_TIME		tStartTime;			//Query start time utc time, valid when iQueryType=1
	NVS_FILE_TIME		tEndTime;			//Query deadline utc time, valid when iQueryType=1
	unsigned long long  iPageNo;			//Current page number iPageNo>=0
	int					iPage;				//Number of entries per page iPageSize>=0 maximum 20
}IrriClientQuery, *pIrriClientQuery;

typedef struct tagIrriClientQueryEx
{		
	int					iType;				//Record classification Refer to the type of information reported by water conservancy
	int					iQueryType;			//Query condition type 0-query by serial number segment 1-query by time segment
	unsigned long long	iSeqStart;			//The query start sequence number is valid when iSeqStart>0, iQueryType=0
	unsigned long long	iSeqStop;			//The query end sequence number is valid when iSeqStop>0, iQueryType=0
	int					iStartTime;			//Query start time utc time, valid when iQueryType=1
	int					iEndTime;			//Query deadline utc time, valid when iQueryType=1
	unsigned long long  iPageNo;			//Current page number iPageNo>=0
	int					iPage;				//Number of entries per page iPageSize>=0 maximum 20
}IrriClientQueryEx, *pIrriClientQueryEx; //This structure is only used for embedded use, and the time is directly passed int

typedef struct tagIrriClientQueryResult
{
	int								iSize;
	int								iType;		//Report information type For details, see the water conservancy reporting information type on the [Water Conservancy Information Reporting Type] page.
	int								iQueryType;	//Query condition type 0-query by serial number segment 1-query by time segment
	unsigned long long				uSeqStart;	//The query start sequence number is valid when iSeqStart>0, iQueryType=0
	unsigned long long				uSeqStop;	//The query end sequence number is valid when iSeqStop>0, iQueryType=0
	NVS_FILE_TIME					tStartTime;	//Query start time utc time, valid when iQueryType=1
	NVS_FILE_TIME					tStopTime;	//Query deadline utc time, valid when iQueryType=1
	unsigned long long				uPageNo;	//Current page number iPageNo>=0
	int								iPageSize;	//Number of entries per page iPageSize>=0 maximum 20
	int								iResult;	//Query result "0-success 1-exceeding the maximum number limit error 2-reading and writing error
	unsigned long long				uMaxSeqNo;	//The maximum sequence number of this type of record iMaxSeqNo>=0
	unsigned long long				iTotal;		//Total number iTotal>=0
	int								iPageTotal;	//Total number of current page data <=20
	int								iPageIndex;	//current page data number 0-19
	IrrigationPara					tIrrigationPara; //Report the specific content
}IrriClientQueryResult, *pIrriClientQueryResult;//

typedef struct tagIrriClientQueryResultEx
{
	int								iSize;
	int								iType;		//Report information type For details, see the water conservancy reporting information type on the [Water Conservancy Information Reporting Type] page.
	int								iQueryType;	//Query condition type 0-query by serial number segment 1-query by time segment
	unsigned long long				uSeqStart;	//The query start sequence number is valid when iSeqStart>0, iQueryType=0
	unsigned long long				uSeqStop;	//The query end sequence number is valid when iSeqStop>0, iQueryType=0
	int								iStartTime;	//Query start time utc time, valid when iQueryType=1
	int								iStopTime;	//Query deadline utc time, valid when iQueryType=1
	unsigned long long				uPageNo;	//Current page number iPageNo>=0
	int								iPageSize;	//Number of entries per page iPageSize>=0 maximum 20
	int								iResult;	//Query result "0-success 1-exceeding the maximum number limit error 2-reading and writing error
	unsigned long long				uMaxSeqNo;	//The maximum sequence number of this type of record iMaxSeqNo>=0
	unsigned long long				iTotal;		//Total number iTotal>=0
	int								iPageTotal;	//int Total number of current page data <=20
	int								iPageIndex;	//int current page data number 0-19
	IrrigationPara					tIrrigationPara; //Report the specific content
}IrriClientQueryResultEx, *pIrriClientQueryResultEx;//This structure is only used for embedded use, and the time is directly passed to int

typedef struct tagWaterDetectPosParam
{
	int			iSceneID;			//Scene ID 0~31 (default 0~15)
	int			iRuleID;			//Rule ID (reserved) 0~15 (default 0)
	int			iPosType;			//Detection area type 0-water level detection
	int			iOperationType;		//Operation type 1-Set detection area 2-Call detection area 3-Delete detection area
	int			iGroundID;			//detection area group number 0-reserved 1~20 is the group number
	int			iPosID;				//Detect preset position number Range: 0~32
	int			iStatus;			//0 - not set 1 - set
	int			iPtzP;				//The horizontal angle of the ball camera p*1000
	int			iPtzT;				//The vertical angle of the ball machine t*1000
	int			iPtzZ;				//Lens zoom ratio z*1000
	int			iAngleValue;		//Inclinometer angle, the inclinometer angle is multiplied by 10000, the unit is degree, the actual range is 0-360
}WaterDetectPosParam, *pWaterDetectPosParam;

typedef struct tagAdjustVersionEx
{
	int				iSceneId;
	int				iRuleID;
	int				iFieldOfVision;
}AdjustVersionEx, *pAdjustVersionEx;

typedef struct tagAdjustVersionResult
{
	int				iSceneId;
	int				iRuleID;
	int				iFieldOfVision;
	int				iResult;
}AdjustVersionResult, *pAdjustVersionResult;

typedef struct tagRtuParam
{
	int				iAddress;
}RtuParam, *pRtuParam;


#define MAX_IRRIGATION_GAUGE_GROUP 50
#define MAX_IRRIGATION_GAUGEPRE_ID	75 
typedef struct tagWaterDetectQuery
{
	int			iSize;
	int			iSceneID;		//0~31 (0~15 is used by default)
	int			iRuleID;		//0~15 (0 is used by default)
	int			iPosType;		//0-water level detection
	int			iGroupID;		//When iPosType is 0, 1~20- query the calibration parameters of the current serial number of this group of water gauges
	int			iTotalPosID;	//Range: 0~32
	int			iPosID;			//When iPosType=0 water level detection: 0-reserved 1-water level detection preset position 2-up-cut preset position 3-down-cut preset position, 10-32 is calibration preset position
	int			iState;			//0 - not set 1 - set
	int			iPtzP;			//p*1000
	int			iPtzT;			//t*1000
	int			iPtzZ;			//z*1000
	int			iAngleValue;	//Multiply the angle of the inclinometer by 10000, the unit is degrees, the actual range is 0-360, and the software is divided by 10000.0 to convert it to float
	int			iResult;		//0 - query succeeds, non-0 fails
}WaterDetectQuery, *pWaterDetectQuery;

typedef struct tagWaterDetectCmd
{
	int			iSceneID;		//0~31 (0~15 is used by default)
	int			iRuleID;		//0~15 (0 is used by default)
	int			iPosType;		//0-water level detection
	int			iGroupID;		//When iPosType is 0, 1~20- query the calibration parameters of the current serial number of this group of water gauges
}WaterDetectCmd, *pWaterDetectCmd;

typedef struct tagNewCommonEnable
{
	int		iEnable; //Lightweight access to general enablement number
}NewCommonEnable,*pNewCommonEnable;

typedef struct tagNewCommonEnableResult
{
	int		iEnable; //Lightweight access to general enablement number
	int		iEnableValue;
}NewCommonEnableResult,*pNewCommonEnableResult;

#define MAX_SERVICE_TYPE		2
typedef struct tagNetServicePara
{
	int			iServiceType;					//1 for HTTPS, 2 for SRTP
	char		pcServerCertificateID[LEN_128]; //Certificate ID up to 128 bytes
	int			iEncryptionAlgo;				//Encryption algorithm 1 represents AES128, 2 represents AES256
	int			iPort;							//SRTP receiving service port number default 322
}NetServicePara, *pNetServicePara;

#define MAX_CERTIFICATE_NUM 16
typedef struct tagCertificate
{
	int			iCount;							//Total number of certificates: 1-16
	int			iNum;							//Certificate serial number
	char		pcServerCertificateID[LEN_128];	//Certificate ID
	char		pcStartTime[LEN_32];			//The start time of the certificate validity period
	char		pcEndTime[LEN_32];				// end of certificate validity period
	int			iState;							//certificate status: 0 abnormal; 1 normal
	int			iUser;							//User: bitwise bit0:http bit1:SRTP
	char		cIssuerCommonName[LEN_32];				//The name of the certificate issuer
	char		cIssuerCountryName[LEN_32];				// country of the certificate issuer
	char		cIssuerStateOrProvinceName[LEN_32];		//province or state of the certificate issuer
	char		cIssuerLocalityName[LEN_32];			//The region of the certificate issuer
	char		cIssuerOrgnazationName[LEN_32];			//Organization of the certificate issuer
	char		cIssuerOrgnazationUnitName[LEN_32];		//The unit of the certificate issuer
	char		cIssuerEmail[LEN_64];					//email of certificate issuer
	char		cSubjectCommonName[LEN_32];				//The device ID of the certificate owner
	char		cSubjectCountryName[LEN_32];			//The country where the certificate belongs to
	char		cSubjectStateOrProvinceName[LEN_32];	//province or state where the certificate belongs to
	char		cSubjectLocalityName[LEN_32];			//The region where the certificate belongs to
	char		cSubjectOrgnazationName[LEN_32];		//The organization of the certificate owner
	char		cSubjectOrgnazationUnitName[LEN_32];	//The unit of the certificate owner
	char		cSubjectEmail[LEN_64];					//The email of the owner of the certificate
	char		cSerialNumber[LEN_64];					//certificate serial number
}Certificate, *pCertificate;


typedef struct tagVideoParam
{
	int			iSize;
	int			iVencType;
	int			iVideoSize;
	int			iMinBitrate;
}VideoParam, *pVideoParam;

typedef struct tagVideoLimit
{
	int				iGroup;
	int				iNum;
	VideoParam		tVideoParam[LEN_128];
}VideoLimit, *pVideoLimit;

typedef struct tagCmdDelFile
{
	int			iType;
	char		cFileName[LEN_128];
}CmdDelFile, *pCmdDelFile;

typedef struct tagCmdDelFileResult
{
	int			iType;
	char		cFileName[LEN_128];
	int			iResult;
}CmdDelFileResult, *pCmdDelFileResult;

typedef struct tagVcaAnySenceAdvanced
{
	int			iSize;
	int			iChannelNo;
	int			iSceneId;
	int			iDevType;
	int			iFocusType;
}VcaAnySenceAdvanced,*pVcaAnySenceAdvanced;

#ifndef MAX_SINGLE_COM_PERIPHERAL_NUM
#define MAX_SINGLE_COM_PERIPHERAL_NUM 255
#endif
typedef struct tagPeripheralInfoEx
{
	int					iComNum;
	int					iPeripheralType;
	int					iPeripheralNum;
	int					iPeripheralAddr[MAX_SINGLE_COM_PERIPHERAL_NUM];
	int                 iEnable[MAX_SINGLE_COM_PERIPHERAL_NUM];
}PeripheralInfoEx, *pPeripheralInfoEx;

typedef struct tagOsdLogo
{
	char	cLogoFile[LEN_256];
	int		iBackColor; //Logo background color
	int		iType;		//Osd Type1: novideo replacement for political-legal synthesis channel 2: full-screen occlusion of political-legal demonstration channel
}OsdLogo,*pOsdLogo;

typedef struct tagCommonVersion
{
	int			iSize;
	int			iVersionID;
	char		cVersion[LEN_32];
}CommonVersion, *pCommonVersion;

typedef struct __tagAlarmPortInfo
{
	int			iArmInPortId;				//Alarm input port number
	int			iArmInEnable;				//Alarm input port open status
	int			iArmInUsage;				// Alarm input port usage
	int			iArmInTigger;				//Alarm disarm trigger mode
	int			iArmInLinkage;				//Disarm linkage item
} AlarmPortInfo;

#define METHOD_VERSION			 1
#define CPLD_VERSION			 2
#define DOME_DRIVE_VERSION		 3
#define DIGITAL_MOVEMENTVERSION	 4
#define TRADE_P2P_VERSION		 5
#define TRADE_ONVIF_VERSION		 6
#define TRADE_ITS_VERSION		 7
#define TRADE_28181_VERSION		 8
#define TRADE_ZFZJ_VERSION		 9
#define TRADE_H323_VERSION		 10
#define TRADE_RTSP_VERSION		 11
#define TRADE_RTMP_VERSION		 12
#define HPD_VERSION				 13
#define FRONTPANEL_VERSION		 14
#define ALGOMODEL_VERSION		 15
#define INTELLIGENT_VERSION		 16
#define LANDMARK_VERSION		 17
#define SECONDDOMEDRIVE_VERSION	 18
#define ENCRYPTCHIP_VERSION		 19
#define ISP_VERSION				 20
#define FACEPADM3VERSION		 21
#define MOBILE_MODULE_VERSION	 22
#define LOW_POWER_CHIP_VERSION   23
#define ALI_METHOD_VERSION		 24
#define MAX_EXTEND_VERSION_COUNT 32

#define DISARM_MANUAL				1
#define DISARM_CYCLE				2
#define DISARM_ALARMINPUT			3

typedef struct tagEmbed_Version
{
	int					iVersionNum;//maxnum = MAX_EXTEND_VERSION_COUNT
	CommonVersion		tCommonVersion[MAX_EXTEND_VERSION_COUNT];
}Embed_Version, *pEmbed_Version; //

typedef struct  tagServer_VersionEx
{
	int			iVersionNum;
	char		cVersion[MAX_EXTEND_VERSION_COUNT][LEN_64];
}Server_VersionEx, *pServer_VersionEx;

typedef struct tagVcaCpcAdvancePart2
{
	int	 iSceneID;
	int  iAlarmTimeout;//Overrun alarm timeout time 0: no timeout; 1~3600 seconds
	int  iDisplayRule; //Whether the rule line is displayed 0: reserved 1: displayed 2: not displayed
	int  iDisplayInfo; //whether the statistics are displayed 0: reserved 1: displayed 2: not displayed
}VcaCpcAdvancePart2;


#define MAX_PRIORITY_LEVEL	30
typedef struct tagVcaRuleSetAdvance
{
	int		iSceneId;	//scene number 0-15
	int		iRuleID;	//rule number 0-31
	int		iPriorityLevel;//priority 0-30
}VcaRuleSetAdvance, *pVcaRuleSetAdvance;

typedef struct tagVideoResolution
{
	int		iWidth;
	int		iHeight;
} VideoResolution, *pVideoResolution;

typedef struct tagXmlSetRegionClipPara
{
	int					iChannelNo;				//Channel number starts from 0 
	int					iStreamNo;				//Code stream number 0: main code stream, 1: secondary code stream, 2: third code
	int					iEnable;				//Whether to enable area clipping, true: enable falae: not enable
	VideoResolution		tClipResolution;		// area clipping resolution
	vca_TPolygon		tClipRegion;			// crop area coordinate parameters
} XmlSetRegionClipPara, *pXmlSetRegionClipPara;

#define MAX_SUPCLIP_RESOLUTION_COUNT	16
typedef struct tagXmlGetRegionClipPara
{
	int					iChannelNo;				//Channel number starts from 0
	int					iStreamNo;				//Code stream number 0: main code stream, 1: secondary code stream, 2: third code
	int					iEnable;				//Whether to enable area clipping, true: enable falae: not enable
	VideoResolution		tCurClipResolution;		// area crop current resolution
	int					iSupClipResolutionCount;	//The device supports the number of cropping resolutions
	VideoResolution		tSupClipResolutionArray[MAX_SUPCLIP_RESOLUTION_COUNT];	//Device supports cropping resolution list
	vca_TPolygon		tClipRegion;			// crop area coordinate parameters
} XmlGetRegionClipPara, *pXmlGetRegionClipPara;

#define  MAX_SUPCOORDINANTE_COUNT			10	
typedef struct tagXmlJudgeRegionInfo
{
	int					iChannelNo;				//Channel number starts from 0
	int					iScence;				//scene/<ID>: scene number, default 0
	int					iRegionInfoID;
	int					iRegionInfoNamePlateCount;
	vca_TPolygon		tNamePlateCoordinate[MAX_SUPCOORDINANTE_COUNT];
	int					iRegionInfoSeatCount;
	vca_TPolygon		tSeatCoordinate[MAX_SUPCOORDINANTE_COUNT];
}XmlJudgeRegionInfo, *pXmlJudgeRegionInfo;

typedef struct tagXmlExpourseSync
{
	int				iChannelNo;					//Channel number starts from 0
	int				iTemplateID;				//template ID
	int				iType;						//different multi-exposure types 0-surveillance image; 1-snapshot image; 2-analysis image; 3-infrared surveillance image; 4-infrared snapshot image; 5-infrared analysis image (not used for now)
	int				iEnable;					//0: Enable 1: Disable
}XmlExpourseSync, *pXmlExpourseSync;

typedef struct tagCreateAuthenticateFile
{
	int					iRequestType;							//Request type 1 represents GB35114 certificate request file
	char					cCountryName[LEN_32];				//nation
	char					cPassword[LEN_32];					//password
	char					cStateOrProvinceName[LEN_32];		//province or state
	char					cLocalityName[LEN_32];				//area
	char					cOrgnazationName[LEN_32];			//organize
	char					cOrgnazationUnitName[LEN_32];		//unit
	char					cEmail[LEN_32];						//mail
	char					cSIPDeviceID[LEN_64];				//Device ID in sip configuration
}CreateAuthenticateFile, *pCreateAuthenticateFile;

typedef struct tagCreateAuthenticateFileResult
{
	int					iRequestType;							//Request type 1 represents GB35114 certificate request file
	int					iState;									//result 0-success other failure
}CreateAuthenticateFileResult, *pCreateAuthenticateFileResult;

typedef struct tagXmlHnrEnable
{
	int				iChannelNo;					//Channel number starts from 0
	int				iTemplateID;				//template ID
	int				iType;						//different multi-exposure types 0-surveillance image; 1-snapshot image; 2-analysis image; 3-infrared surveillance image; 4-infrared snapshot image; 5-infrared analysis image (not used for now)
	int				iEnable;					//0: Enable 1: Disable
}XmlHnrEnable, *pXmlHnrEnable;

typedef struct tagXmlSplicingParam
{
	int				iChannelNo;					//Channel number starts from 0
	int				iSplicingSection;			//Splicing section distance Unit: meters Range: 1m~10000m
}XmlSplicingParam, *pXmlSplicingParam;

#define MAX_DESINITY_NUM 3
typedef struct tagDesityLevel
{
	int				iLevelID;			//represents the area density level number
	int				iCountLimit;		//represents the number of people at the regional density level, range: 1-999999
	int				iDutyLimit;			//Represents the duty cycle of the density level of the area, range: 0-100%
}DesityLevel, *pDesityLevel;

#define MAX_REGION_COUNT 10
typedef struct tagValidRegion
{
	int				iRegionID;				//detection area number
	int				iRegionEnable;			//Represents whether the detection area is valid, 1: valid, 0: invalid
	int				iRationEnable;			//Represents whether the duty cycle is enabled, 1: enabled, 0: not enabled
	char			cRegionName[LEN_64];	// area name
	int				iOsdType;				//Represents the superposition type of regional characters, 0-none (not superimposed), 1-number of people, 2-number of people/level/duty ratio
	int				iOsdPosX;				// Area character overlay abscissa: 10,000 ratio
	int				iOsdPosY;				//Regional characters superimposed ordinate: 10,000 ratio
	int				iDestylevelCount;		//The number of area density level configuration
	DesityLevel		tDesityLevel[MAX_DESINITY_NUM]; 
	vca_TPolygon	tClipRegion;
}ValidRegion, *pValidRegion;

typedef struct tagValidRegionList
{
	int				iRegionCount;
	ValidRegion		tValidRegion[MAX_REGION_COUNT];
}ValidRegionList, *pValidRegionList;

#define MAX_VALID_REGION_NUM 8
#define COLOR_TYPE_RED			0//red,green,yellow,blue,purple,cyan,black,white
#define COLOR_TYPE_GREEN		1
#define COLOR_TYPE_YELLOW		2
#define COLOR_TYPE_BLUE			3
#define COLOR_TYPE_PURPLE		4
#define COLOR_TYPE_CYAN			5
#define COLOR_TYPE_BLACK		6
#define COLOR_TYPE_WHITE		7

typedef struct tagXmlPersonnelDestiny
{
	int					iChannelNo;								//Channel number, assignment starts from 0
	int					iSceneID;								//scene number, starting from 0
	int					iRuleID;								//Rule number, starting from 1
	int					iDeviceType;							//device type 0 nvr 1 ipc
	int					iEnable;			 					//Whether the algorithm is enabled: 0 is not enabled, 1 is enabled
	int					iSensitive;								//sensitivity: 0~100 (default: 50)
	int					iDisPlayRule;							//Display rules: 1-display, 0-do not display
	int					iDisPlayStat;							//Display alarm count: 1-display, 0-do not display
	int					iDisPlayTarget;							//Display target: 1-display, 0-do not display
	int					iMinSize;								//Maximum size 8-100 Default 25
	int					iMaxSize;								//Minimum size 1-50 default 8
	int					iColor;									//Color: 0-red, 1-green, 2-yellow, 3-blue, 4-purple, 5-cyan, 6-black, 7-white
	int					iAlarmColor;							//Alarm color, same as above
	int					iValidRegionCount;						//List of detection areas, the number of areas is 1~8
	ValidRegion			tValidRegion[MAX_REGION_COUNT];
	int					iMaskRegionCount;						//List of masked areas, the number of areas from 0 to 8 may not exist
	vca_TPolygon		tMaskRegionList[MAX_VALID_REGION_NUM];
}XmlPersonnelDestiny, *pXmlPersonnelDestiny;

typedef struct tagAirLinesPlan
{
	int					iSceneId;				//Scenario number 0~31 (0~15 is used by default), reserved
	int					iPlanType;				//Route plan generation type 0-reserved, 1-generated according to the vertical line, 2-generated at equal intervals
	int					iWayPointInterval;		//Waypoint spacing is valid when iPlanType=2, range: 0~10000000, unit: mm
	int					iResult;				//Flight route generation result 0-success, others-failure
	unsigned long long	ullStartLongitude;		//The longitude of the starting waypoint, the floating point number is multiplied by 10 to the 14th power
	unsigned long long	ullStartLatitude;		//The latitude of the starting waypoint, the floating point number is multiplied by 10 to the 14th power
	unsigned long long	ullEndLongitude;		//The longitude of the end waypoint, the floating point number is multiplied by 10 to the 14th power
	unsigned long long	ullEndLatitude;			//The latitude of the end waypoint, the floating point number is multiplied by 10 to the 14th power
	int					iRetest;				//0-reserved 1-return-to-home retest enabled 2-return-to-home retest disabled
}AirLinesPlan, *pAirLinesPlan;

typedef struct tagQueryAirLineInfo
{
	int					iSceneId;	//Scene number 0~31 reserved
	int					iPageNo;	//Page number iPageNo>=0
	int					iPageSize;	//Number of entries per page iPageSize>=0 maximum 20
	int					iParamNum;	//Number of parameters required for each message
}QueryAirLineInfo, *pQueryAirLineInfo;

typedef struct tagLocationInfo
{
	unsigned long long	ullSize;				//structure size
	unsigned long long	ullStartLongitude;		//The longitude of the starting waypoint, the floating point number is multiplied by 10 to the 14th power
	unsigned long long	ullStartLatitude;		//The latitude of the starting waypoint, the floating point number is multiplied by 10 to the 14th power
}LocationInfo, *pLocationInfo;

#define MAX_LOCATION_COUNT	20
typedef struct tagQueryAirLineInfoResult
{
	int					iSceneId;
	int					iTotal;		//total number
	int					iPageNo;	//page number
	int					iPageSize;	//current page number
	int					iParamNum;	//Number of parameters for each group of results
	LocationInfo		tLocationInfo[MAX_LOCATION_COUNT];
}QueryAirLineInfoResult, *pQueryAirLineInfoResult;

//ITS*OPTIM_PART2 Set/get license plate minimum size protocol deprecated
//typedef struct tagMinSizeLicensePlate
//{
//	int iSceneId;      //Scene ID
//	int iMinSize;      //Minimum size of license plate
//}MinSizeLicensePlate, *pMinSizeLicensePlate;

typedef struct tagCalibratePosition
{
	int				iLeft;
	int				iTop;
	int				iRight;
	int				iBottom;
}CalibratePosition, *pCalibratePosition;

typedef struct tagXmlGetCalibrateParam
{
	int						iChannelNo;
	CalibratePosition		tCalibratePosition;
}XmlGetCalibrateParam, *pXmlGetCalibrateParam;

typedef struct tagXmlGetCalibrateResultParam
{
	int			iPtzP;		//<pan> unit: degree, actual value x1000
	int			iPtzT;		//<tilt> unit: degree, actual value x1000
	int			iPtzZ;		//unit: magnification, actual value x1000
}XmlGetCalibrateResultParam, *ptagXmlGetCalibrateResultParam;

typedef struct tagXmlAngelViewParam
{
	int			iChannelNo;//channel number, starting from 0
	int			iHorizontalAngle;//Horizontal viewing angle 0~100 (represents -50% to 50%)
	int			iVerticalAngle;//Vertical viewing angle 0~100 (represents -50% to 50%)
}XmlAngelViewParam, *pXmlAngelViewParam;

//INNER*PARAGET*LINKSOUNDTIME  The protocol is temporarily out of use, there is a problem with the function, and the embedded is not implemented
//typedef struct tagAlarmLinkSoundPara
//{
//	int			iStructSize;
//	int			iSoundTime;			//Alarm linkage sound prompt duration
//} AlarmLinkSoundPara, *pAlarmLinkSoundPara;

#define MAX_PIC_COUNT	9	//Maximum number of host video channels corresponding to multi-screen
#define SHOW_MODE_ONE				0x01
#define SHOW_MODE_TWO				0x02
#define SHOW_MODE_THREE_FIRST		0x03
#define SHOW_MODE_THREE_SECOND		0x13
#define SHOW_MODE_FOUR_FIRST		0x04
#define SHOW_MODE_FOUR_SECOND		0x14
#define SHOW_MODE_FOUR_THIRD		0x24
#define SHOW_MODE_FIVE				0x05
#define SHOW_MODE_SIX				0x06
#define SHOW_MODE_SEVEN				0x07
#define SHOW_MODE_EIGHT				0x08
#define SHOW_MODE_NINE				0x09
#define SHOW_MODE_CUSTOM1			0xF1
#define SHOW_MODE_CUSTOM2			0xF2
#define SHOW_MODE_CUSTOM3			0xF3
#define SHOW_MODE_CUSTOM4			0xF4
#define SHOW_MODE_CUSTOM5			0xF5
#define SHOW_MODE_CUSTOM6			0xF6
#define SHOW_MODE_CUSTOM7			0xF7
#define SHOW_MODE_CUSTOM8			0xF8
#define SHOW_MODE_CUSTOM9			0xF9

typedef struct tagPicToChan
{							//The following two parameters are sent in a list, indicating the host video channel corresponding to each screen, that is, setting the display position of each physical input channel in the multi-screen, and the channel parameters cannot be repeated
	int			iPicId;		//Screen number, range 0~8, 0 means screen 1
	int			iChn;		//Channel number, range 0~14, 0 means channel 1
} PicToChan, *pPicToChan;

typedef struct tagXmlPreviewModeParam
{
	int			iPreviewId;	//Output device, 0x01-main screen (VGA/HDMI1), 0x02-secondary screen (HDMI2)
	int			iType;		//Switching mode, 0x00-preview setting, 0x01-excitation switching, 0x02-excitation end switching, 0x03-UI setting multi-screen
	int			iPicMode;	//Display mode, 0x01-1 screen, 0x02-2 screen, 0x03-3 screen the first mode, 0x13-3 screen the second mode,
							//The first mode of 0x04-4 screen, the second mode of 0x14-4 screen, the third mode of 0x24-4 screen, 0x05~0x09-5 screen~9 screen,
							//0xf*(*=1~9) User-defined screen;
	int			iPicToChanSize;//The size of the host structure corresponding to the multi-screen
	PicToChan	tPicChanList[MAX_PIC_COUNT];
} XmlPreviewModeParam, *pXmlPreviewModeParam;

#define MAX_AUDIOCHAN_COUNT	128		//Maximum number of audio channels
#define GETALL_AUDIOCHN		0xFE	//Read all audio channel information
typedef struct tagXmlBestirChnParam
{
	int iStruSize;			//structure size
	int iAudioChn;			//Audio channel, valid range 0x00~0x7f, all channels 0xfe
	int iPriority;			//Priority, the valid range is 0x00~0x0f, the smaller the value, the higher the level, 0x10 means the channel is not enabled
	int iVideoChn;			//Video channel, the valid range is 0x00~0x07, corresponding to the 8-channel video input of the host in turn
	int iLinkPtzEnable;		//Link PTZ enable, the valid range is true/false
	int iPtzAddr;			//The address of the fast ball, the valid range is 0x00~0xfd, 0xfe indicates that the channel is a fixed point
	int iPresetbit;			//Preset, the valid range is 0x01~0xfe;//Special preset
	int iNameId;			//Name number: 1 byte, the default number is 0 (reserved)
	int iSensitivity;		//Sensitivity, audio detection threshold, range 1~255; Hand in hand MIC audio detection range is 2~100
} XmlBestirChnParam, *pXmlBestirChnParam;

typedef struct tagXmlBestirChnParamArr
{
	int					iCount;		//Array of valid values
	XmlBestirChnParam	tXmlBestirChnParam[MAX_AUDIOCHAN_COUNT];
} XmlBestirChnParamArr, *pXmlBestirChnParamArr;

typedef struct tagXmlBestirStateParam
{
	int		iMode;						
	int		iAudioChn;
	int		iVideoChn;
	int		iMute;
	int		iVolume;
}XmlBestirStateParam, *pXmlBestirStateParam;

#define			SCREENSHOWCOUNT		10
#define			VGNCHNCOUNT			15
typedef struct tagXmlScreenEnable
{
	int		iScreenid;				//Display output channel number, range: 1~10, corresponding to 10 outputs on the rear panel
	int		iEnable;				//Whether to output, false-no output, true-output
}XmlScreenEnable, *pXmlScreenEnable;

typedef struct tagXmlProof
{
	int			iProofState;			// Multi-screen proof 1 output status
	int			iProofState1;			// Multi-screen proof 2 output status
}XmlProof, *pXmlProof;

typedef struct tagXMLVgaSwitchinfoParam
{
	int					iViChn;			//vga input channel number, range: 1-12 (the number of vga corresponding to the hardware) 13-14 (HDMI multi-screen) 15 (HDMI wireless projection)
	int					iScreenCount;
	XmlScreenEnable		tScreenlist[SCREENSHOWCOUNT];
	XmlProof			tProofState;
	int					iMixAoChn;			//Mixing channel number, range: 0/1, 0-no mixing, 1-mixing
}XmlVgaSwitchinfoParam, *pXmlVgaSwitchinfoParam;



typedef struct tagReferenceCoordinate
{
	int	iX;
	int	iY;
	int	iZ;
} ReferenceCoordinate,*pReferenceCoordinate;

#define REFERENCE_POINT_NUM_MAX 20

typedef struct tagCalibrationReference
{
	int iSize;													//structure size
	int	iSceneId;												//Scene ID 0~15
	int	iPointNum;												//Number of reference object coordinate points 4~10
	ReferenceCoordinate tPointImg[REFERENCE_POINT_NUM_MAX];		// pixel coordinates
	ReferenceCoordinate tPointWld[REFERENCE_POINT_NUM_MAX];		//world coordinates
	int iIpcHigh;												//Camera installation height
	ReferenceCoordinate tIpcPara;								//The camera installation point is relative to the reference origin coordinate parameters
	ReferenceCoordinate tCoordinateOPara;						//Map coordinate system O point parameters
	ReferenceCoordinate tCoordinateXPara;						//The parameters of the selected point on the x-axis of the map coordinate system
	ReferenceCoordinate tCoordinateYPara;						//The parameters of the selected point on the y-axis of the map coordinate system
} CalibrationReferenceInfo,*pCalibrationReferenceInfo;


#define JUDGE_ANALYZE_LATE					0
#define JUDGE_ANALYZE_LEAVE					1
#define JUDGE_ANALYZE_HALFWAY				2
#define JUDGE_ANALYZE_ABSENT				3
#define JUDGE_ANALYZE_CLOTHDETECT			4
#define JUDGE_ANALYZE_BADAGEDETECT			5
#define JUDGE_ANALYZE_NAMEPLATE				6
#define JUDGE_ANALYZE_CALL					7
#define JUDGE_ANALYZE_TYPE_MAX				8

typedef struct tagJudgeAnyParam
{
	int			iSize;
	int			iAnalyeType;	//The analysis type of the judge's bench, the types are: 0-late; 1-leave early; 2-leave halfway; 3-absence; 4-uniform detection; 5-legal emblem detection; 6-sign recognition; 7-call detection
	int			iEnable;		// Whether the current type is enabled.
	int			iRegionListCount;//Number of valid areas
	int			iRegionList[LEN_16];		// Effective area ID list, multiple areas are separated by ',', such as: 1, 2, 3.
	int			iNpValidListCount;	// The number of areas blocked by the number plate, the ID list, and multiple areas are separated by ',', such as: 1, 2, 3. List of number plate blocking areas, [valid in number plate recognition function].
	int			iNpValidList[LEN_16];		//ID list, multiple areas are separated by ',', such as: 1, 2, 3. List of number plate blocking areas, [valid in number plate recognition function]
	int			iSensitivity;	//Sensitivity: 0~100 Default value 50
	int			iMinSize;		//Minimum size 0~100 default s
	int			iMaxSize;		//Maximum size 0~100 Default 25
	int			iLeaveTime;		//Allow leave time unit s, 1~3600, default value: 300
}JudgeAnyParam, *pJudgeAnyParam;

typedef struct	tagXmlJudgeAnyInfo
{
	int				iChannel;		//channel number
	int				iScene;			//Scene number, the default is 0
	int				iDisplayRule;	//whether to display the rule 0: not display 1: display
	int				iDisplayStat;	//whether to display the status 0: not display 1: display
	int				iDisplayTarget;	//Whether to display the target box 0: not display 1: display
	int				iTypeCount;		//Set the number of judge behavior analysis algorithms
	JudgeAnyParam	tParam[JUDGE_ANALYZE_TYPE_MAX];
}XmlJudgeAnyInfo, *pXmlJudgeAnyInfo;



typedef struct	tagXmlJudgeCaseConfig
{
	int			iChannel;		//Channel number
	int			iSceneID;		//Scene number, the default is 0
	int			iPartInNum;		//The maximum number of people attending the judge's bench is 16 [only valid when caseControl=trial]
	int			iCaseControl;	// 0: open; 1 close; 2 adjourn; 3 adjourn end; 
}XmlJudgeCaseConfig, *pXmlJudgeCaseConfig;


/*The simple command code is as follows: only accept enable=true of PUT, does not support GET
0x0001, the central control restores the factory settings.
0x0011, restore the voice excitation binding channel settings.
0x0021, the proof switch is restored to the default.
0x0032, Hand in hand mic operation: Initialize all mic addresses.
0x0033, Hand in hand mic operation: reset all mic addresses.
0x0034, Hand in hand mic operation: close all mics.

The complex command code is as follows: with value parameter, only supports PUT but not GET
0x0311, Manual stimulus test. value=MIC number, corresponding to 16 mic configurations in the configuration file, range: 0~15.
0x0321, to demonstrate the application of switching parameters. value=vga input channel, the range is 1-12 (the number of vga corresponding to the hardware).
0x0332, the number of hand-in-hand mics. value=number of mics, ranging from 0 to 128.
0x0333, Hand in hand mic on/off. value represents mic id, ranging from 1 to 128; enable true=on/false=off.
0x0334, Hand in hand mic enable/disable. value represents mic id, range 1~128; enable true=enable/false=disable.

The parameter type code is as follows: Support PUT/GET
0x0101, touch screen startup status. true=enabled, false=disabled (factory default).
0x0111, Incentive control mode. value=control mode, 0x00-manual audio excitation, 0x01-automatic excitation, 0x02-manual video excitation.
0x0112, the start time of the excitation delay. Reserved, the default is 0, the interface cannot be set.
0x0113, Excitation delay stop time. How long the audio disappears, the audio is considered to disappear, and the state before the excitation is restored. value=time value, range: 0~100, unit is 100ms.

0x0114, whether to enable close-up switching. true=enabled, false=disabled (factory default)
0x0115, whether the screen is restored after the stimulation ends. true=do not restore, false=restore (factory default).
0x0131, mic type. value=mic type, 0-hand-in-hand microphone, 1-point-to-point microphone (default).
0x0132, enable hand in hand mic controller. true=enabled, false=disabled (factory default).

0x0161, Bluetooth device name. value=Name string, length 1-20 bytes, do not contain invisible characters.
0x0162, Bluetooth pairing password. value=password string, the length is fixed to 6 bytes, the value range of each byte is '0'-'9', the default value: "000001".
0x0163, Bluetooth pairing code enable status. true=A pairing code is required to connect. false=No need to enter pairing code to connect (factory default).

The special parameter type code is as follows: only GET is supported
0x0231, query the hand-in-hand mic online list. value=Online mic list, format "1,2,5,...,16".
0x0252, Query the status of the strong power controller. value=status list, format "1,0,0,0", sorted by controller number, 1=online/0=offline.
0x0261, read the status of the Bluetooth device. value=status code, 0-idle state, no broadcast and no connection; 1-module is broadcasting; 2-module is connected.
*/
typedef struct	tagXmlCommonEnable
{
	int			iType;//As shown above
	int			iEnable;//On behalf of enable, 1: open, 0: close
	char		cValue[LEN_32];//Representative parameter
}XmlCommonEnable, *pXmlCommonEnable;

typedef struct tagXmlCommonProgress
{
	int			iType;			//Get the progress type; 1- face base map export 2- total number of face retrieval queries 3- heat map asynchronous statistics 4- target alarm asynchronous statistics 5- channel alarm asynchronous statistics 6- asynchronous report export 9- WIFI hotspot parameter setting progress 10 - Calibration status query 11 - Scene switching status query 17 - Face access control user data export box; 18 - Face access control user data import box; 19 Face access control batch add user data zip , 20 - Face access control delete user data, 21-Face access control offline event export, 25-Splicing setting status query
	int			iState;			//Status, 0-not imported/not exported/calibrated/not scene switched/not set to stitching, 1-import/export/calibration/scene switching/stitching, 2-import/export/calibration successful/scene switching successful/splicing success, 3-import/export/calibration failure/scene switching failure/splicing failure
	int			iProgress;		//<pro>Progress value, 0-100
	int			iResultNum;		// handle the number of results
}XmlCommonProgress, *pXmlCommonProgress;

typedef struct tagXmlSessionInfo
{
	unsigned long long			iSessionID;
}XmlSessionInfo, *pXmlSessionInfo;

#ifndef EVENT_VIDEODETECT
#define EVENT_VIDEODETECT 10
#endif

#ifndef EVENT_JUDGE_BEHAVIOR_ANALYZE
#define EVENT_JUDGE_BEHAVIOR_ANALYZE 90
#endif

#ifndef EVENT_AUDIODETECT
#define EVENT_AUDIODETECT 16
#endif

#ifndef MAX_DEVICE_TYPE_COUNT 
#define MAX_DEVICE_TYPE_COUNT	2
#endif

#ifndef ALARM_TYPE_CUR_MAX
#define ALARM_TYPE_CUR_MAX		48
#endif

#ifndef MAX_SCENE_ALARM_NUM
#define MAX_SCENE_ALARM_NUM     16
#endif

#ifndef MAX_RULE_NUM_EX
#define MAX_RULE_NUM_EX			16
#endif

#ifndef ALARM_EVENT_MAX
#define ALARM_EVENT_MAX			91
#endif


#define MAX_CHANNEL_VCAALARMINFO (MAX_DEVICE_TYPE_COUNT*MAX_SCENE_ALARM_NUM*MAX_RULE_NUM_EX*ALARM_EVENT_MAX)
typedef struct tagCurVcaAlarmInfo
{

	int					iDeviceType;							//device type 0 nvr 1 ipc
	int                 iAlarmState;							//Alarm status 1, alarm; 0, alarm
	char				cAlarmTime[LEN_20];						//Alarm time: format: year-month-day-week-hour-minute-second-millisecond
																//Example: 2011090120101056: Monday, November 9, 2020, 20:10:10, 560 milliseconds
																//Milliseconds is the value after dividing the actual value by 10, for example, 560ms is actually assigned as 56=560/10
	int					iAlarmType;								//alarm type

	int					iSceneID;								//Scene ID: 0-15 (valid when iType=4-intelligent analysis, other fixed 0)
	int					iRuleID;								//Rule ID: 0-15 (valid when iType=4-intelligent analysis, other fixed 0)
	int					iEventType;			 					//Event type, when iType=4-intelligent analysis, reference (intelligent analysis list)
																//When iAlarmType=10001, it means the alarm subtype 0: top failure, 1: bottom failure, 2: elevator abnormal emergency stop, 3: elevator overspeed, 4: elevator stop outside the door area,
																//5: Don't open the door after arriving at the station, 6: The elevator shakes, 7: Open the door and take the elevator, 8: Trapped, 9: Active alarm 10: Sensor failure 11: Electric vehicle enters the elevator
																//12: Drop 13: Safety loop alarm 14: Video occlusion alarm 15: Open door alarm

	union {
		int iVideoDiagnosis;		//When iEventType=10-video diagnosis, it means int type, alarm subtype is bitwise 1-alarm 0-elimination: bit0-scene change; bit1-signal missing; bit2-brightness too bright; bit3-brightness too dark; bit4 - blurred video;
									//bit5- video color cast; bit6-noise interference; bit7-screen freeze; bit8-artificial interference; bit9-PTZ out of control; bit10-artificial occlusion; bit11-abnormal contrast; Stripe interference.
		int iJudgeBehaviorAnalysis;//When iEventType=90 - judge's behavior analysis, it means int type, alarm subtype is bitwise 1 - alarm 0 - alarm elimination: 0 - late; bit1 - leave early; bit2 - leave halfway; bit3 - absent; bit4 - uniform detection; bit5 - French emblem detection; bit6 - sign identification; bit7 - phone call detection.
	
		int iAudioDiagnosis;        //When iEvnetType=16-audio diagnosis, it means int type, the alarm subtype is bitwise 1-alarm 0-alarm: bit0: audio loss bit1: audio abnormal
	};	
}CurVcaAlarmInfo;

typedef struct tagChannelVcaAlarmInfo
{
	int iCount;  //Number of valid values
	CurVcaAlarmInfo tCurAlarmInfo[MAX_CHANNEL_VCAALARMINFO];
}ChannelVcaAlarmInfo;

#define MAX_CHANNEL_NOVCAALARMINFO (MAX_DEVICE_TYPE_COUNT*ALARM_TYPE_CUR_MAX)
typedef struct tagCurNoVcaAlarmInfo
{
	int					iDeviceType;							//device type 0 nvr 1 ipc
	int                 iAlarmState;							//Alarm status 1, alarm; 0, alarm
	char				cAlarmTime[LEN_20];						//Alarm time: format: year-month-day-week-hour-minute-second-millisecond
																//Example: 2011090120101056: Monday, November 9, 2020, 20:10:10, 560 milliseconds
																//Milliseconds is the value after dividing the actual value by 10, for example, 560ms is actually assigned as 56=560/10
	int					iAlarmType;								//alarm type
	int					iSceneID;								//Scene ID: 0-15 (valid when iType=4-intelligent analysis, other fixed 0)
	int					iRuleID;								//Rule ID: 0-15 (valid when iType=4-intelligent analysis, other fixed 0)
	int					iEventType;			 					//Event type When iAlarmType=10001, it means alarm sub-type 0: top failure, 1: squat failure, 2: elevator abnormal emergency stop, 3: elevator overspeed, 4: stop outside the door zone, 5: stop after arrival Open the door, 6: The elevator shakes, 7: Open the door and take the elevator, 8: Trapped, 9: Active alarm 10: Sensor failure 11: Electric vehicle enters the elevator

}CurNoVcaAlarmInfo, *pCurNoVcaAlarmInfo;

typedef struct tagChannelNoVcaAlarmInfo
{
	int iCount;  //Number of valid values
	CurNoVcaAlarmInfo tCurAlarmInfo[MAX_CHANNEL_NOVCAALARMINFO];
}ChannelNoVcaAlarmInfo;

typedef struct tagChannelCurAlarmInfo
{
	//Intelligent analysis of alarm information
	int iCurVcaAlarmInfoStructSize;//Intelligent alarm information CurVcaAlarmInfostructure size, pass in parameters, no information can be obtained without passing
	ChannelVcaAlarmInfo tChannelVcaAlarmInfo;

	//Non-intelligent analysis of alarm information
	int iCurNoVcaAlarmInfoStructSize;//Non-smart alarm information ChannelNoVcaAlarmInfo structure size, incoming parameters, no information can be obtained without passing
	ChannelNoVcaAlarmInfo tChannelNoVcaAlarmInfo;
}ChannelCurAlarmInfo;


typedef struct tagXmlH323ChnNoParam
{
	int iH323GroupId;				//H323 number,default 0
	int iMainSrcChnNo;				//Encode main stream channel number
	int	iSubSrcChnNo;				//Encode sub stream channel number
	int	iMainDecChnNo;				//Decode main stream channel number
	int	iSubDecChnNo;				//Decode sub stream channel number

}XmlH323ChnNoParam;

#define MAX_H323CALLID   4
#define MAX_H323GROUPID  4

typedef struct tagXmlH323LocalParam
{
	
	int iListenPort;				//Listen port
	char cLocalNo[LEN_64];			//Terminal number
	char cPassWord[LEN_64];			//Encrytion password
	int iIdCodeType;				//ID code mode,0-UTF-8, 1-Unicode
	int iAnwTypeForCall;			//Responds by call:0-automatic,1-manual,2-not disturb

	int iGKMode;					//GK Mode:0-disable,1-designation,2-auto search
	char cGKAddress[LEN_64];		//GK address,64 bytes
	int iGKPort;					//GK port
	char cRegisterName[LEN_64];		//Register Name,64 bytes
	int iGKEncrytionType;			//GK Encrytion mode,0-shut down,1-automatic,2-zhongxing,3-xinshitong,4-sike

	int iCount;
	XmlH323ChnNoParam tXmlH323ChnNoParam[MAX_H323GROUPID];

}XmlH323LocalParam, *pXmlH323LocalParam;


typedef struct tagXmlCallState
{

	int iH323CallId;				//Session configuration number: 0~3
	int iH323GroupId;				//H323 number, default 0, range 0~3
	char cIpAddress[LEN_64];		//IP address
	int iPort;						//The port number
	int iCallType;					//H323 call type, default 0, 0-H323, 1-SIP, 2-Auto
    int iSipNetLinkType;            //Signaling connection mode during sip call 0 - UDP, 1 - TCP, valid during sip call. default udp
	int iCallState;					//H323 conference status 0-Idle 1-Calling 2-Connected 3-The other party rejects 4-The other party is closed 5-Remote incoming call 6-Call failed

}XmlCallState;



#define MAX_H323CALLSTATE  MAX_H323GROUPID*MAX_H323CALLID

typedef struct tagXmlH323CallState
{

	int iGKState;									//H323 gatekeeper status, 0-not online, 1-online;
	int iCount;										// array valid values
	XmlCallState  tXmlCallState[MAX_H323CALLSTATE]; 

}XmlH323CallState,*pXmlH323CallState;

typedef struct tagXmlH323SingleDev
{

	int  iSetType;					//Setting type, 0 default (add/modify), 1 hang up, 2 call, 3 answer, 4 reject, 5 delete
	int  iStreamType;				//h323 video stream type, 0 main stream, 1 auxiliary stream
	int  iH323CallId;				//Session configuration number: 0~3
	int  iH323GroupId;				//H323 number, default 0, range 0~3
	int  iCallType;					//H323 call type, default 0, 0-H323, 1-SIP, 2-Auto
	int  iSipNetLinkType;           //Signaling connection mode during sip call 0 - UDP, 1 - TCP, valid during sip call. default udp
	int  iCallMode;					//call mode, 0-pure audio 1-audio and video
	int  iCallRate;					//Call rate, 64kbps-8Mbps
	char cIpAddress[LEN_64];		//IP address
	int  iPort;						//The port number
	char cNetName[LEN_64];			//device number
	char cUri[LEN_64];				//URI characters
	char cCallMsg[LEN_64];			// dial information
}XmlH323SingleDev;

#define MAX_H323ITEMCOUNT  MAX_H323CALLSTATE
typedef struct tagXmlH323ArrDev
{								
	int iCount;										// array valid values
	XmlH323SingleDev  tXmlDevInfo[MAX_H323ITEMCOUNT]; 

}XmlH323ArrDev,*pXmlH323ArrDev;

typedef struct tagXmlH323SingleSubVideo
{

	int  iSubVideoType;				//Auxiliary stream status, 0 disconnected, 1 connected
	int  iH323CallId;				//Session configuration number: 0~3
}XmlH323SingleSubVideo;

typedef struct tagXmlH323ArrSubVideo
{								
	int iCount;										//Array of valid values
	XmlH323SingleSubVideo  tXmlSubVideo[MAX_H323GROUPID]; 

}XmlH323ArrSubVideo,*pXmlH323ArrSubVideo;

#define MAX_COMMONDATA_LEN		(32*1024)

typedef struct tagCommonData
{		
	int					iDataType;					//Data type 0: User data in the law enforcement case handling area
	int					iDataLen;					// total length of data
	char				cData[MAX_COMMONDATA_LEN];	//binary data
}CommonData,*pCommonData;


typedef struct tagPtzOperation
{
	int					iSceneId;	//Scene ID (reserved) 0~31 (default 0~15)
	int					iOptType;	//PTZ Operation Type 0-Reserved 1-Vertical PTZ Correction
}PtzOperation, *pPtzOperation;

typedef struct	tagXmlScheduleEnable
{
	int			iDayOfWeek;		
	int			iItemEnable;	//Whether to enable
}XmlScheduleEnable;

typedef struct tagPtzOperationResult
{
	int					iSceneId;		//Scene ID (reserved) 0~31 (default 0~15)
	int					iOptType;		//PTZ Operation Type 0-Reserved 1-Vertical PTZ Correction
	int					iResult;		//Set result 0-success, non-0 means failure
	char				cResultInfo[LEN_512];	//Result information Valid when the iResult field is not 0 Indicates the error information corresponding to the error code
}PtzOperationResult, *pPtzOperationResult;

typedef struct
{
	unsigned short 		iHour;   				/* Hour */
	unsigned short 		iMinute; 				/* Minute */
	unsigned short 		iSecond; 				/* Second */
} HourMinuteSecond;

typedef struct	tagScheduleTimeRange
{
	HourMinuteSecond        tBeginTime;	//Starting time
	HourMinuteSecond		tEndTime;	//End Time
}ScheduleTimeRange;



typedef struct	tagScheduleWeekTimeRange
{
	int						 iDayOfWeek;		
	ScheduleTimeRange        tScheduleTimeRange;	
}ScheduleWeekTimeRange;


typedef struct	tagSchedule
{
	int         iType;			//Judge's behavior analysis: [late-arrive late; JUDGE_ANALYZE_LATE early-leave early; JUDGE_ANALYZE_LEAVE halfWay-leave halfway JUDGE_ANALYZE_HALFWAY; absent-absence; clothDetect-uniform detection; badgeDetect-legal emblem detection; namePlate-sign recognition; call-call detection]
	int			iChannel;		//channel number
	int			iSceneID;		//Scene number, the default is 0
	char        cID[LEN_32];			//represents the input port
	char        cEventType[LEN_32];		// 
	char        cInputIOPortID[LEN_32];
	char        cOutputIOPortID[LEN_32];
	char        cVideoInputChannelID[LEN_32];

	int            iScheduleEnableCount;
	XmlScheduleEnable tScheduleEnable[LEN_64];

	int				      iScheduleWeekTimeRangeCount;
	ScheduleWeekTimeRange tScheduleWeekTimeRange[LEN_64];

	int					iScheduleHolidayTimeRangeCount;
	ScheduleTimeRange	tScheduleHolidayTimeRange[LEN_64];

}XmlSchedule, *pXmlSchedule;

typedef struct tagXmlSmartPicQueryCondition
{
	char			cChnLst[LEN_64]; //Channel list, comma separated: "1,2,3,4"
	int				iPageNo;
	int				iPageSize;
	char			cType[LEN_16];
	char			cSubType[LEN_16];
	NVS_FILE_TIME	tBeginTime;
	NVS_FILE_TIME	tEndTime;

}XmlSmartPicQueryCondition,*pXmlSmartPicQueryCondition;


typedef struct tagXmlSmartPicQueryResult
{
	int		iIndex;
	char	cPath[LEN_64];
	int     iChannel;
	char	cPicTime[LEN_16];
	char    cType[LEN_16];
	char	cSubType[LEN_64];
	int     iPicSize;
}XmlSmartPicQueryResult;

#define MAX_SMART_PIC_QUERTY_RESULT_NUM LEN_64
typedef struct tagXmlSmartPicQueryResultArr
{
	int		iTotalCount;
	int		iPageSize;
	XmlSmartPicQueryResult tXmlSmartPicQueryResult[MAX_SMART_PIC_QUERTY_RESULT_NUM];

}XmlSmartPicQueryResultArr,*pXmlSmartPicQueryResultArr;


//Elevator business
typedef struct tagElevatorMonitor
{
	int					iChannelNo;			// channel number reserved
	int					iStartShockThreshold;//Start shock threshold Unit: mgal Range: 0-100000
	int					iMoveSpeed;			//Normal running speed Unit: mm/s Range: 0-3500
	int					iBodyInductionMode;	//person detection mode 0-video detection 1-PIR 2-automatic
	int					iEbikeDetectEnable;	//Electric vehicle entering elevator alarm 0-disable 1-enable
	int					iSwaySensitivity;	//Shake alarm sensitivity range 0-100
	int					iTopLimit;			// top floor
	int					iBottomLimit;		// lowest floor
	int					iMainFloor;			// base station layer
	int					iLevelingMode;		//Leveling signal valid type 0-low valid 1-high valid 2-upper edge (reserved) 3-lower edge (reserved)
	int					iOpenDoorMode;		//valid type of door switch signal 0-low valid 1-high valid 2-upper edge (reserved) 3-lower edge (reserved)
	int					iMaintenanceMode;	//Check valid type 0-low valid 1-high valid 2-upper edge (reserved) 3-lower edge (reserved)
	int					iCrashStopMode;		//Emergency stop valid type 0-low valid 1-high valid 2-upper edge (reserved) 3-lower edge (reserved)
	int					iPIRMode;			//PIR signal valid type 0-low valid 1-high valid 2-upper edge (reserved) 3-lower edge (reserved)
	int					iDefaultHeight;		//Default floor height(mm)
	int					iStoreyNum;			//The total number of floors, which is used when the floor table is automatically generated
}ElevatorMonitor, *pElevatorMonitor;

#define MIN_LOOR_LEVING -20
typedef struct tagElevatorStoreyInfo
{
	int					iChannelNo;					// channel number reserved
	int					iStartFloor;				//start floor
	int					iEndFloor;					//end floor
	int					iFloorHeight[LEN_256];		//The height of the floor, representing the height from -20 to 235 floors, iFloorHeight[0] represents the height of -20 floors, accumulated in turn,
													//iFloorHeight[20] represents the height of the 1st floor, and so on. The conversion relationship is: Floor number - MIN_LOOR_LEVING is the subscript of the height array, and the floor number is 0 to represent the 1st floor
	char				cStoreyDisplayList[LEN_256][LEN_32];	//Floors 1 to 256 Display information. The string is limited to 32 bytes. The encoding mode is UTF-8
}ElevatorStoreyInfo,*pElevatorStoreyInfo;


typedef struct tagElevatorState
{
	int		iChannelNo;		// channel number reserved
	int		iFloor;			//floor code current floor
	int		iDirection ;	//Direction Direction: 0-no direction 1-upward 2-downward
	int		iSpeed;			//running speed current running speed
	int		iTemperature;	//Temperature temperature value (unit: Celsius*10)
	int		iHumidity;		//humidity relative humidity (unit: %*10)
	int		iBindBrake;		//Brake state 0-brake closed 1-brake open
	int		iMaintenance;	//Service Status 0 - Nonservice Status 1 - Service Status
	int		iLeveling;		//Leveling status 0-no longer leveling 1-leveling
	int		iOpenDoor;		//Car door status 0-Car door closed 1-Car door open
	int		iCrashStop;		//Emergency stop status 0-normal 1-emergency stop
	int		iBodyInduction;	//person detection status 0-no one 1-someone
	int		iMainFloor;		//Base station status 0-no longer base station 1-in base station
	int		iAcceler;		//Longitudinal acceleration, currently running longitudinal acceleration value * 1000, retain three valid data (unit m/s2)
	char	cFloorDisplay[LEN_32];		//String limit 32 byte, encode format:UTF-8
}ElevatorState,*pElevatorState;

typedef struct tagElevatorStatistics
{
	int			iChannelNo;			//channel number reserved
	int			iBindBrakeCn;		//Brake times Cumulative statistics of brake times
	int			iOpenDoorCn;		//Door opening and closing times Cumulative statistics door opening and closing times
	int			iOperationMileage;	//Running distance Cumulative statistical running distance Unit mm
	int			iOperationTime;		//Elapsed time, cumulative statistical elapsed time (in s)
}ElevatorStatistics,*pElevatorStatistics;

#define	 SDK_BIT_COUNT_INT					32			//Indicates that an int has 32 bits
typedef struct tagElevatorAllState
{
	int		iChannelNo;		//Channel number	obligate
	int		iFloor;			//Floor code	Current floor
	int		iDirection ;	//direction	Direction: 0 - no direction 1 - up 2 - down
	int		iSpeed;			//Running speed	Current operating speed
	int		iTemperature;	//Temperature value (unit: Celsius * 10) (After subtracting 1000 from the software value, divide by 10, with an accuracy of 0.13001. An illegal value indicates that no data has been detected)
	int		iHumidity;		//humidity	Relative humidity(unit: %*10)(After subtracting 1000 from the software value, divide by 10, with an accuracy of 0.13001. An illegal value indicates that no data has been detected)
	int		iBindBrake;		//Holding brake status	0 - Gate closed 1 - Gate open
	int		iMaintenance;	//Service status	0 - Non-service status 1 - Service status
	int		iLeveling;		//Leveled state	0 - not in the flat 1 - in the flat layer
	int		iOpenDoor;		//Car door status	0 - Car door closed 1 - Car door open
	int		iCrashStop;		//Emergency stop status	0 - normal 1 - emergency stop
	int		iBodyInduction;	//Personnel detection status	0 - no one 1 - manned
	int		iMainFloor;		//Base station status	0 - Not at the base station 1 - On the base station
	int		iAcceler;		//Longitudinal acceleration, currently running longitudinal acceleration value * 1000, retain three valid data (unit m/s2)

	int		iBindBrakeCn;		//Number of brakes	Cumulative statistics of the number of holding brakes
	int		iOpenDoorCn;		//The number of times the door was opened and closed	Cumulative statistics of the number of times the door is opened and closed
	int		iOperationMileage;	//Running distance	Cumulative statistical running distance in mm
	int		iOperationTime;		//Elapsed time, cumulative statistical elapsed time (in s)

	int		iAlarmList[SDK_BIT_COUNT_INT];//Equipment abnormal alarm event, enable in position 1-Alarm occurs 0-No alarm, bit0: Top failure Bit1: Squat bottom fault Bit2: Elevator abnormal emergency stop bit3: Elevator overspeed Bit4: Stop outside the door area bit5: Do not open the door after arriving at the station
	//bit6: elevator shaking bit7: opening doors and stairsbit8: trapping people bit9: active alarm bit10: sensor failure bit11: electric vehicle entering the ladderbit12: falling bit13: safety circuit alarm bit14:cover alarm

	char    cAlarmTime[LEN_32];			//Format: year-month-day-week-hour-minute-second-milliseconds, milliseconds is the actual value divided by the value after 10, such as 560ms The actual assignment is 56=560/10, 2011090120101056: Monday, November 9, 2020 20:10:10 seconds 560 milliseconds
	char	cFloorDisplay[LEN_32];		//String limit 32 byte, encode format:UTF-8
}ElevatorAllState,*pElevatorAllState;


#define MAX_3D_TRANSFROM_NUM 8 //32 Private protocols will be too long

#define USE_CUR_DEV_PTZINFO 0
#define USE_SET_PTZINFO		1

typedef struct tagXmlThreeDimTransCondition
{
	int				iChannelNo;         //Channel number Source data channel number

	int				iPtzSet;			//0-Use the current ptz information of the device channel for conversion 1-Specify using iPan, iTile, iZoom for conversion

	int				iPan;				//Actual value*1000
	int				iTilt;				//Actual value*1000
	int				iZoom;				//Actual value*1000

	int				iAimChannelNo;		//target channel number

	int				iCount;
	TPoint			tTPoint[MAX_3D_TRANSFROM_NUM];		//Ten thousandth ratio

	unsigned int    uiRecvTimeOut;//Receive protocol timeout ms, it is recommended to set between 3000-10000
	
}XmlThreeDimTransCondition,*pXmlThreeDimTransCondition;

typedef struct
{
	char cResult[LEN_8];     //Processing result success-conversion successful error-abnormal data busy-device is busy
	int iX;
	int iY;
} TransResultPoint;

typedef struct tagXmlThreeDimTransResult
{
	int              iCount;
	TransResultPoint tTransResultPoint[MAX_3D_TRANSFROM_NUM];
}XmlThreeDimTransResult;

#define MAX_ONVIFVCAALARM_ARRAY_COUNT		32
#define ONVIF_VCAALARM_SERIAL_NUMBER		1
#define ONVIF_VCAALARM_TEMPERATURE			2
typedef struct tagOvfVcaAlarmPara
{
	int					iParaType;					//Parameter type, 1-serial number; 2-temperature;
	char				cParam[LEN_64];				//parameter
} OvfVcaAlarmPara, *pOvfVcaAlarmPara;

typedef struct tagOnvifVcaAlarm
{
	int					iChannelNo;					//Channel number Identifies the channel for intelligent analysis
	int					iState;						//Status 1, alarm; 0, alarm
	int					iEventType;					//event type
	int					iArrayCount;				//Number of parameter groups followed by n groups of parameters, up to 32 groups
	int					iParaCount;					//The number of parameters in each group
	int					iParaStructSize;			//sizeof(OvfVcaAlarmPara)
	OvfVcaAlarmPara		tOvfVcaAlarmPara[MAX_ONVIFVCAALARM_ARRAY_COUNT];
} OnvifVcaAlarm, *pOnvifVcaAlarm;

typedef struct tagXmlZFChnInfo
{
	int				iChnNo;         //Channel number When Type=0: the value range depends on the device type
									//When Type=1: the value is 0~32, the MIC input of the host
									//When Type=2: the value is 0~127, the MIC input of the host
									//When Type=3: value 0~32

	int				iChnNameType;   //When Type=0, select the content:
									//1-judge bench, 2-plaintiff bench, 3-prosecution bench, 4-appeal bench, 5-defendant bench, 6-defense bench, 7-appeal bench, 8-suspect bench, 
									//9-witness bench, 10 - Auditorium, 11- Panorama, 12- Simultaneous Interpretation, 13- Evidence 1, 14- Evidence 2, 15- Witness Protection, 
									//16- Witness Box 2, 100- Composite Screen, 101- Remote 1, 102- Remote 2, 103 - Remote 3, 104 - Remote 4,200 - Spare 1, 201 - Spare 2
									//When Type=1, select the content: 300- Clerk's Computer, 301- Prosecution Stand, 302- Defense Stand, 303- Witness Stand, 304- Multimedia, 305- Evidence Booth, When Type=2, select the content: 400 - presiding judge, 401 - juror
}XmlZFChnInfo,*pXmlZFChnInfo;

#ifndef MAX_SDK_CHANNEL_NUM
#define MAX_SDK_CHANNEL_NUM 360
#endif 

#define ZF_CHANNEL_TYPE_VIDEO		0
#define ZF_CHANNEL_TYPE_DEMOINPUT	1
#define ZF_CHANNEL_TYPE_MIC			2
#define ZF_CHANNEL_TYPE_DEMOOUTPUT	3

typedef struct tagXmlZFChnInfoArr
{
	int				 iType;//Channel type, 0-video channel, 1-proof input, 2-point-to-point/hand-in-hand MIC, 3-proof output
	int              iCount;
	XmlZFChnInfo	 tXmlZFChnInfo[MAX_SDK_CHANNEL_NUM];
}XmlZFChnInfoArr,*pXmlZFChnInfoArr;

typedef struct tagRefBoundaryInfo
{
	int					iSceneId;								//Scene ID 0~15 has no practical significance for the time being, use the value of 0
	int					iEnable;								//Enable
	int					iPointNum;								//Number of boundary points 4~20
	ReferenceCoordinate	tWldPointCoord[REFERENCE_POINT_NUM_MAX];//World point coordinates x:y:z The coordinates currently in the world coordinate system
																//The value range of xyz is 0-20000000 (representing -10000.000m-10000.000m)
																//10000000 is an invalid value, the minimum valid value is 1 (0.001m)
} RefBoundaryInfo, *pRefBoundaryInfo;

#define	MAX_RADAR_LINK_SCENE_NUM		32
typedef struct tagRadarLinkSceneInfo
{
	int					iSceneId;		//Scene ID  0~31
	int					iStarPosDis;	//Detection scene start position 0~100000, unit: cm
	int					iEndPosDis;		//Detection scene end position 0~100000, unit: cm
} RadarLinkSceneInfo, pRadarLinkSceneInfo;

typedef struct tagRadarLinkSceneArr
{
	int					iParaListNum;						//Number of valid linkage scene parameters 0~32
	int					iParaCnt;							//The number of parameters in each group is currently 3, scene ID * start position of detection scene * end position of detection scene
	int					iRadarLinkSceneInfoSize;			//The size of a RadarLinkSceneInfo structure
	RadarLinkSceneInfo	tRadarLinkSceneInfo[MAX_RADAR_LINK_SCENE_NUM];	//Scene parameter information
} RadarLinkSceneArr, *pRadarLinkSceneArr;

#define MAX_WATERMARK_LENGTH  256
typedef struct tagDigitalWaterMark
{
	int					iEnable;								//Enable or not, 0: Disable 1: Enable
	char				cWatermarkData[MAX_WATERMARK_LENGTH];	//User-set digital watermark string
} DigitalWaterMark, *pDigitalWaterMark;

typedef struct tagHuTemValue
{
	int					iSize;
	int					iChannelNo;
	int					iType;
	NVS_FILE_TIME		tOccurTime;
	int					iValue;
}HuTemValue, *pHuTemValue;

typedef struct tagGetHuTemValue
{
	int					iSize;
	int					iChannelNo;
	int					iType;			//0:temperature 1:humidity 2:differential pressure
}GetHuTemValue, *pGetHuTemValue;

typedef struct tagWaterOutFall
{
	int					iSize;
	int					iChannelNo;
	int					iDevType;		//0-IPC,1-NVR
	int					iSceneID;		//The ID Of Scene 0~15
	int                 iRuleID;		//The ID Of Rule 0~7
	int                 iValid;			
	int					iColor;					
	int                 iAlarmColor;             
	int                 iDisplayRule;     
	int                 iDisplayStat;   
	int                 iDisplayTarget;    
	int                 iMiniSize;      
	int                 iMaxSize;		
	int                 iSensitivity;		
	int					iRegionNum;					
	vca_TPolygonEx		stRegionPointCoordinate[MAX_DETECT_AREA_NUM];
	vca_TLine			stRegionDirectionLine[MAX_DETECT_AREA_NUM];
}WaterOutFall, *pWaterOutFall;

#define	MAX_REGIONCOORD_NUM		32
#define MAX_REGIONFALL_COUNT	8

typedef struct tagValidRegionFall
{
	int					iRegionNo;					//It represents the detection area number, and the area code range is 1~8
	int					iRegionEnabled;				//Indicates whether the detection region is valid, true: valid, false: invalid
	int					iOsdType;					//Represents the area character overlay type, 0-none (no superposition), 1-high-altitude parabolic alarm
	int					iOsdPosX;					//Represents the superposition of regional characters abscissa: ten-thousandths
	int					iOsdPosY;					//Represents the superposition ordinate of regional characters: 10,000 parts
	vca_TPolygonEx		tRegionCoord;				//Represents a list of regional coordinates, the number of coordinates is 3~32
} ValidRegionFall, *pValidRegionFall;

#define FALLINGOBJECT_VALID_REGION	0
#define FALLINGOBJECT_MASK_REGION	1
typedef struct tagXmlFallingObject
{
	int					iRuleId;					//Rule number 0~15
	int					iChannelNo;					//Channel number
	int					iSceneId;					//scene ID
	int					iModel;						//mode 0-nvr 1-ipc
	int					iEnabled;					//Valid, true: enabled, false: not enabled
	int					iSensitivity;				//Sensitivity: 0~100 (default: 50)
	int					iDisPlayRule;				//Show alert rules: true - show, false - do not display
	int					iDisPlayStat;				//Display alarm count: true - display, false - do not display
	int					iDisPlayTarget;				//Display target: true - show, false - do not show
	int					iDisPlayTrack;				//Show tracks: true - show, false - do not show
	int 				iMinSize;					//Minimum size 1-50 default 8
	int 				iMaxSize;					//Maximum size 8-100 Default 25
	int 				iValidRegionCount;			//Represents the list of detection areas, the number of areas is 1~8
	ValidRegionFall		tValidRegion[MAX_REGIONFALL_COUNT];
	int 				iMaskRegionCount;			//Represents the list of blocked regions, the number of regions is 0~8
	vca_TPolygonEx		tMaskRegion[MAX_REGIONFALL_COUNT];
} XmlFallingObject, *pXmlFallingObject;

#define MAX_MIXAUDIOSRC_NUM							32
#define MAX_MIXAUDIOCONFIG_NUM						8

typedef struct tagAudioSrcInfo
{
	char				cAudioSrcName[LEN_32];		//The mix enters the source name "local, remoteAll, remote1, remote2, remote3, remote4, micAll, mic1, mic3, mic5, mic7, proof, exp1, exp2, exp3, exp4, expOthr"
	int					iEnabled;					//Enable 0 - Off 1 - On
} AudioSrcInfo, *pAudioSrcInfo;

typedef struct tagMixAudioConfig
{
	int					iAudioSrcNum;				//The number of mix input sources
	char				cOutPutName[LEN_32];		//The name of the mix output "local, hard, localChn, vcChn, hdmi1, hdmi2"
	AudioSrcInfo		tAudioSrcName[MAX_MIXAUDIOSRC_NUM];
} MixAudioConfig, *pMixAudioConfig;

typedef struct tagXmlMixAudioConfigList
{
	int					iAudioConfigNum;			//The number of list members
	MixAudioConfig		tMixAudioConfig[MAX_MIXAUDIOCONFIG_NUM];
} XmlMixAudioConfigList, *pXmlMixAudioConfigList;

#define MAX_REGION_COUNT_CLOTH	8

typedef struct tagValidRgPoliceCloth
{
	int					iRegionNo;					//Represents the detection area number, the area number range 1~8
	int					iRegionEnabled;				//Indicates whether the detection region is valid, true: valid, false: invalid
	vca_TPolygonEx		tRegionCoord;				//Represents a list of regional coordinates and the number of coordinates 3~32
} ValidRgPoliceCloth, *pValidRgPoliceCloth;

typedef struct tagXmlPoliceCloth
{
	int					iRuleId;					//Rule number 0~15
	int					iChannelNo;					//Channel number
	int					iSceneId;					//scene ID
	int					iModel;						//mode 0-nvr 1-ipc
	int					iEnabled;					//Valid, true: enabled, false: not enabled
	int					iSensitivity;				//Sensitivity: 0~100 (default: 50)
	int					iDisPlayRule;				//Show alert rules: true - show, false - do not display
	int					iDisPlayStat;				//Display alarm count: true - display, false - do not display
	int					iDisPlayTarget;				//Display target: true - show, false - do not show
	int					iMinSize;					//Minimum size 1-50 (default 2) percentage
	int					iMaxSize;					//Maximum size 8-100 (default 25) percentage
	int					iValidRegionCount;			//Represents the list of detection areas, the number of areas is 1~8
	ValidRgPoliceCloth	tValidRegion[MAX_REGION_COUNT_CLOTH];
	int					iMaskRegionCount;			//Represents the list of blocked regions, the number of regions is 0~8
	vca_TPolygonEx		tMaskRegion[MAX_REGION_COUNT_CLOTH];
} XmlPoliceCloth, *pXmlPoliceCloth;

typedef struct tagValidRgPrisonerCloth
{
	int					iRegionNo;					//It represents the detection area number, and the area code range is 1~8
	int					iRegionEnabled;				//Indicates whether the detection region is valid, true: valid, false: invalid
	vca_TPolygonEx		tRegionCoord;				//Represents a list of regional coordinates, the number of coordinates is 3~32
} ValidRgPrisonerCloth, *pValidRgPrisonerCloth;

typedef struct tagXmlPrisonerCloth
{
	int						iRuleId;				//Rule number 0~15
	int						iChannelNo;				//Channel number
	int						iSceneId;				//scene ID
	int						iModel;					//mode 0-nvr 1-ipc
	int						iEnabled;				//Valid, true: enabled, false: not enabled
	int						iSensitivity;			//Sensitivity: 0~100 (default: 50)
	int						iDisPlayRule;			//Show alert rules: true - show, false - do not display
	int						iDisPlayStat;			//Display alarm count: true - display, false - do not display
	int						iDisPlayTarget;			//Display target: true - show, false - do not show
	int						iMinSize;				//Minimum size 1-50 (default 2) percentage
	int						iMaxSize;				//Maximum size 8-100 (default 25) percentage
	int						iValidRegionCount;		//Represents the list of detection areas, the number of areas is 1~8
	ValidRgPrisonerCloth	tValidRegion[MAX_REGION_COUNT_CLOTH];
	int						iMaskRegionCount;		//Represents the list of blocked regions, the number of regions is 0~8
	vca_TPolygonEx			tMaskRegion[MAX_REGION_COUNT_CLOTH];
} XmlPrisonerCloth, *pXmlPrisonerCloth;

#define MAX_REGION_COUNT_QUEUE_STAND	8

typedef struct tagValidRgQueueStand
{
	int					iRegionNo;					//It represents the detection area number, and the area code range is 1~8
	int					iRegionEnabled;				//Indicates whether the detection region is valid, true: valid, false: invalid
	vca_TPolygonEx		tRegionCoord;				//Represents a list of regional coordinates, the number of coordinates is 3~32
} ValidRgQueueStand, *pValidRgQueueStand;

typedef struct tagXmlQueueStand
{
	int					iRuleId;					//Rule number 0~15
	int					iChannelNo;					//Channel number
	int					iSceneId;					//scene ID
	int					iModel;						//mode 0-nvr 1-ipc
	int					iEnabled;					//Valid, true: enabled, false: not enabled
	int					iSensitivity;				//Sensitivity: 0~100 (default: 50)
	int					iDisPlayRule;				//Show alert rules: true - show, false - do not display
	int					iDisPlayStat;				//Display alarm count: true - display, false - do not display
	int					iDisPlayTarget;				//Display target: true - show, false - do not show
	int					iMinSize;					//Minimum size 1-50 (default 2) percentage
	int					iMaxSize;					//Maximum size 8-100 (default 25) percentage
	int					iAlarmTime;					//Minimum alarm interval: 0-7200 seconds Default 30
	int					iValidRegionCount;			//Represents the list of detection areas, the number of areas is 1~8
	ValidRgQueueStand	tValidRegion[MAX_REGION_COUNT_QUEUE_STAND];
	int					iMaskRegionCount;			//Represents the list of blocked regions, the number of regions is 0~8
	vca_TPolygonEx		tMaskRegion[MAX_REGION_COUNT_QUEUE_STAND];
} XmlQueueStand, *pXmlQueueStand;

typedef struct tagIrriDataParam
{
	int iIrriDataType;		//Water conservancy data type
	int	iIrriDataEnable;	//Water conservancy data reporting enable 1 0-disable, 1-enable
	int	iIrriDataInterval;	//Water conservancy data reporting interval 1 unit: seconds, range: 60~86400 seconds
    int iCorrectionValueK;  //Water quality data correction value K
    int iCorrectionValueB;  //Water quality data correction value B
}IrriDataParam,pIrriDataParam;

#define MAX_IRRIDATAPARAM_NUM   128
#define MAX_IRRIDATAPARAM_PAGESIZE   20
typedef struct tagIrriDataUploadParam
{
	int	iDevType;		//Device Type	0-IPC,1-NVR
	int	iSceneID;		//Scene ID(reserve)	0-15
	int	iRuleID;		//Rule ID(reserve)	0-15
	int iTotalNum;
	int iPageSize;      //pagesize max value is MAX_IRRIDATAPARAM_PAGESIZE
	int iIrriDataParamSize;
	IrriDataParam tIrriDataParam[MAX_IRRIDATAPARAM_NUM];
} IrriDataUploadParam, *pIrriDataUploadParam;

typedef struct tagSpecLightParam
{
	int	iDevType;		//Device Type	0-IPC,1-NVR
	int	iSceneID;		//Scene ID(reserve)	0-15
	int	iRuleID;		//Rule ID(reserve)	0-15
	int	iCtrlType;		//Control mode 0-automatic, 1-manual
	int	iBrightness;	//Spectral light source brightness range: 0-100, valid when iCtrlType=1
} SpecLightParam, *pSpecLightParam;

typedef struct tagWaterQualityWiper
{
	int	iDevType;		//Device Type	0-IPC,1-NVR
	int	iSceneID;		//Scene ID(reserve)	0-15
	int	iRuleID;		//Rule ID(reserve)	0-15
	int	iTimeTurn;		//Regular cleaning 0-off, 1-on
	int	iInterval;		//Cleaning interval unit: seconds, range: 60~86400 seconds
} WaterQualityWiper, *pWaterQualityWiper;

typedef struct tagWaterElecFence
{
	int	iEnable;		//Electronic fence 0-closed, 1-open
	int	iRadius;		//Fence radius unit: mm, range: 1~10000000
	int	iLongitude;		//Longitude (east and west) 0-E, 1-W 
	int	iLonDegree;		//Longitude - degree 0-180
	int	iLonMinute;		//Longitude - minutes 0-59
	int	iLonSecond;		///Longitude - seconds 0-59.99 * 100
	int	iLatitude;		//Latitude (south and north) 0-S, 1-N
	int	iLatDegree;		//Latitude - Degrees 0-90
	int	iLatMinute;		//Latitude - minute 0-59
	int	iLatSecond;		//Latitude - seconds 0-59.99 * 100
} WaterElecFence, *pWaterElecFence;

typedef struct tagWaterQualityAdjust
{
    int iAdjustType;        //Spectral correction type 0 - Reserved 1 - Original factory air correction debugging 2 - Original factory purified water correction debugging 3 - Site air correction debugging 4 - Site purified water correction debugging
    int iResult;            //The returned result is 0 - Success (starting spectral correction), and non 0 indicates failure
} WaterQualityAdjust, *pWaterQualityAdjust;

typedef struct tagWaterQualityAdjustInfo
{
    int iAdjustType;              //Spectral correction type 0 - Reserved 1 - Original factory air correction debugging 2 - Original factory purified water correction debugging 3 - Site air correction debugging 4 - Site purified water correction debugging
    int iAdjustStatus;            //Spectral correction status 0-uncorrected debugging 1-corrected debugging
    int iAdjustTime;              //Spectral correction time is valid when iAdjustType is not equal to 0, UTC time (no time zone)
    int iAdjustTemperature;       //The temperature during spectral correction is valid when iAdjustType is not equal to 0, unit: degree centigrade, range: -10.0-60.0, and multiplied by 10 when taking a value
} WaterQualityAdjustInfo, *pWaterQualityAdjustInfo;


typedef struct tagIrriAlgExtInfo
{
	char cExtInfo[LEN_1024]; //Maximum 1024 bytes of algorithm extension information
} IrriAlgExtInfo, *pIrriAlgExtInfo;

typedef struct tagXmlPlateInfoQueryCondition
{
	int				iChannelNo;         
	int				iPageNo;			//Page number
	int				iPageSize;			//Page size 0<iPageSize<=32
	int				iPlateLibIndex;		//License plate library Id number, starting with 1, range 1-128, do not search -1
	char			cPlateNum[LEN_32];	//license plate number
}XmlPlateInfoQueryCondition,*pXmlPlateInfoQueryCondition;

typedef struct tagXmlPlateInfoQueryResult
{
	int			iIndex;				//Page index
	int			iPlateLibIndex;		//License plate library Id number
	long long 	llPlateInfoIndex;	//License plate information Id number
	char		cPlateNum[LEN_32];	//license plate number
}XmlPlateInfoQueryResult,*pXmlPlateInfoQueryResult;

#define MAX_PLATE_PAGESIZE 32
typedef struct tagXmlPlateInfoQueryResultPage
{
	int						iTotalCount;	
	int						iPageSize;		
	XmlPlateInfoQueryResult tResultInfo[MAX_PLATE_PAGESIZE];
}XmlPlateInfoQueryResultPage,*pXmlPlateInfoQueryResultPage;

typedef struct tagXmlPlateInfoParas
{
	int		  iChannelNo;
	int		  iPlateLibIndex;
	long long llPlateInfoIndex;	//llPlateInfoIndex=0 Add license plate information, llPlateInfoIndex>0 Modify license plate information
	char	  cPlateNum[LEN_32];
}XmlPlateInfoParas,*pXmlPlateInfoParas;

typedef struct tagXmlPlateInfoResult
{
	long long	llPlateInfoIndex;	//>=1:License plate information Id number, -1:Duplicate license plate, -2:The number of license plates is full
}XmlPlateInfoResult,*pXmlPlateInfoResult;

#define MAX_PLATE_LIB_NUM	128
typedef struct tagXmlPlateLibItem
{
	int					iPlateLibIndex;				// License plate library Id serial number, starting from 1, range 1-128
	char				cPlateLibName[LEN_64];		// License plate library name, up to 63 bytes
	char				cPlateLibRemark[LEN_128];	// License plate library description information, 127 characters
} XmlPlateLibItem, *pXmlPlateLibItem;
typedef struct tagXmlPlateLibInfo
{
	int					iChannel;					// Channel number
	int					iMaxNum;					// The maximum number of license plates supported
	int					iUsedNum;					// Number of license plates used
	int					iMaxLibNum;					// The maximum number of license plate libraries supported
	int					iLibUsedNum;				// The number of license plate libraries used
	XmlPlateLibItem		tPlateLibItemList[MAX_PLATE_LIB_NUM];
} XmlPlateLibInfo, *pXmlPlateLibInfo;

typedef struct tagXmlPositionColorIn
{
	int		iChannelNo;
	int		iScreenX;	//Video image horizontal coordinates, range 0-9999
	int		iScreenY;	//Video image ordinate, range 0-9999
}XmlPositionColorIn,*pXmlPositionColorIn;

typedef struct tagXmlPositionColorResult
{
	char	cColor[LEN_128];		//Target color,red/yellow/blue/green/black/white/gray/purple
}XmlPositionColorResult,*pXmlPositionColorResult;

#define MAX_STRATEGY_REGION_POINT	8
typedef struct tagXmlStrategyConditionRule
{
	int		iIndex;										//Condition number, range1-8
	char	cType[LEN_32];								//people, car, colour, audioLost, audioAbnormal
	char	cColor[LEN_128];								//Target color, red/yellow/blue/green/black/white/gray/purple
	int		iEvent;										//Target event, 0- Enter, 1- Leave, 2- Stay
	int		iTime;										//The retention time, range 1-60, seconds
	int		iSensitivity;								//Sensitivity, range 0-100
	int		iRegionNum;									//Number of regional coordinate points
	TPoint	tRegionPoint[MAX_STRATEGY_REGION_POINT];	//The horizontal and vertical coordinates of the region, Ten-thousandth ratio
	int		iTwoWayAlarm;								//Two-way alarm，1-Take Effect，0-Inoperative
}XmlStrategyConditionRule,*pXmlStrategyConditionRule;

#define MAX_STRATEGY_NUM	8
typedef struct tagXmlStrategyCondition
{
	int							iChannelNo;
	int							iSceneID;
	int							iStrategyNum;
	XmlStrategyConditionRule	tRule[MAX_STRATEGY_NUM];
}XmlStrategyCondition,*pXmlStrategyCondition;

typedef struct tagXmlStrategyInputCondition
{
	int		iIndex;				//Policy number, range1-4
	int		iEnabled;			//Whether it is valid or not, 1- Enable, 0- Disable
	char	cRuleName[LEN_32];	//Rule name
	char	cCondition[LEN_32];	//Indicates the condition list. If there are multiple conditions, separate them with commas (,)
}XmlStrategyInputCondition,*pXmlStrategyInputCondition;

#define MAX_CONDITION_NUM	4
typedef struct tagXmlStrategyInput
{
	int							iChannelNo;
	int							iSceneID;
	int							iMaxRank;		//Maximum number of combination conditions for active policy
	int							iStrategyNum;
	XmlStrategyInputCondition	tCondition[MAX_CONDITION_NUM];
}XmlStrategyInput,*pXmlStrategyInput;

typedef struct tagXmlPlateLibParas
{
	int					iChannel;					// Channel Number
	int					iIndex;						// License plate library Id serial number, starting from 1, range 1~128
	char				cPlateLibName[LEN_64];		// License plate library name, maximun 63 bytes
	char				cPlateLibRemark[LEN_128];	// License plate library description information, maximun 127 bytes
} XmlPlateLibParas, *pXmlPlateLibParas;

typedef struct tagXmlPlateDeleteInfo
{
	int					iChannel;					// Channel Number
	int					iIndex;						// License plate library Id serial number, starting from 1, range 1~128
} XmlPlateDeleteInfo, *pXmlPlateDeleteInfo;

typedef struct tagVcaOfflineQueryData
{
	int					iBeginTime;					// start time	from 1970-1-1 second count UTC time
	int					iEndTime;					// end tiem 	from 1970-1-1 second count UTC time max qurey one day
	int					iTotal;						// total count	qurey result count from start time to end time
	int					iFlag;						// Start end flag 0 Start 1 End
} VcaOfflineQueryData, *pVcaOfflineQueryData;

typedef struct tagXmlTempDetectBaseParam
{
	int		iEnable;
	int		iShowTempBar;
	int		iShowMaxTemp;
	int		iShowMinTemp;
	int		iShowAverageTemp;
	int		iShowVISTempInfo;
	int		iShowTHMTempInfo;
	int		iEnableSunReflectFilter;
	int		iEnableSunReflectFilterTip;
	int		iSunReflectFilterSensitivity;
	int		iTempUnit;
	int		iDataRefreshInterval;
	int		iTempInfoShowPosition;
	int		iTempDetectMode;
	char	cTempDetectRange[LEN_64];
	int		iAlarmTimeInterval;
}XmlTempDetectBaseParam,*pXmlTempDetectBaseParam;

typedef struct tagClimbWallAlertPara
{
	int     iChannelNo;         
	int     iSceneID;           
	int     iEventNum;			 //Climb over the wall warning number
	int     iSensitivity;        //sensitivity
	int     iValid;              //This event detects whether this event is enabled
	int     iDisplayRule;        //Whether the rule is displayed
	int     iDisplayStat;        //Alarm counting statistics are displayed
	int     iDisplayTarget;      //Whether the target box is displayed
	int     iColor;              //Area color
	int     iAlarmColor;         //The color of the area at the time of alarm
	int     iMiniSize;           //Minimum size
	int     iMaxSize;            //Maximum size
}ClimbWallAlertPara,*pClimbWallAlertPara;

typedef struct tagTempRangeInfo
{
	int			iTempUnit;
	char		cHighGaintempRange[LEN_32];
	char		cLowGaintempRange[LEN_32];
}TempRangeInfo,*pTempRangeInfo;

#define TEMP_RANGE_NUM_MAX 4
typedef struct tagXmlTempRangeMapList
{
	int				iChannelNo;
	int				iTempUnitNum;
	TempRangeInfo	tTempRangeInfo[TEMP_RANGE_NUM_MAX];
}XmlTempRangeMapList,*pXmlTempRangeMapList;

typedef struct tagXmlFaceTrackInfo
{
	 int			iEnabled;
}XmlFaceTrackInfo,*pXmlFaceTrackInfo;

typedef struct tagWaterColorPara
{
    int     iChannelNo;             //channel number
    int     iSceneID;               //Scenario ID
    int     iRuleID;                //Rule ID
    int     iValid;                 //Is this event detection valid
    int     iColor;		            //Region color 1: Red 2: Green 3: Yellow 4: Blue 5: Purple 6: Cyan 7: Black 8: White (default: Green)
    int     iAlarmColor;            //Color of the alarm area 1: Red 2: Green 3: Yellow 4: Blue 5: Purple 6: Cyan 7: Black 8: White (default: Red)
    int     iDisplayRule;           //Is the rule displayed
    int     iDisplayStat;           //Is the alarm count statistics displayed
    int     iAlarmColorEnable;      //Enable alarm color
    int     iSensitivity;           //sensitivity
    int     iSizeMin;               //Minimum size of detection target
    int     iSizeMax;               //Maximum size of detection target
    vca_TPolygonEx     stDetectArea;        //Detection area
}WaterColorPara,*pWaterColorPara;


typedef struct tagRecupLoadPath
{	
	int		iSize;
	int     iRetCode;               //Error code 0: success, <0: failure
	char	cPath[LEN_256];			//Upload path
}RecupLoadPath,*pRecupLoadPath;

typedef struct tagRecupLoadAddParam
{	
	int				iSize;
	int				iChannelNo;             //0~n-1, main stream video; n~2n-1, substream video
	int				iFileSize;				//Size limit: 0 to 1048576000 (1000M) Unit: byte
	NVS_FILE_TIME	tStartTime; 			//Recording start time
	NVS_FILE_TIME	tStopTime; 				//End of recording time
	char			cFileFullPath[LEN_256];	//The full ftp upload path is in UTF-8 format
	char			cFileMd5[LEN_64];		//MD5 of the video file
}RecupLoadAddParam,*pRecupLoadAddParam;

typedef struct tagRecupLoadAddResult
{	
	int				iSize;
	int				iChannelNo;           //0~n-1, main stream video; n~2n-1, substream video
	int				iRetCode;             //0: successful; -1000: The dump queue is busy and try again later. -1001: The parameter is invalid. -1002: The file does not exist. -1003: The file exceeds 1 GB. -1004: invalid file; -1005: The MD5 check fails.
}RecupLoadAddResult,*pRecupLoadAddResult;

typedef struct tagRecupLoadAddProgress
{	
	int		iSize;
	char	cFileFullPath[LEN_256];       //The full ftp upload path is in UTF-8 format
}RecupLoadAddProgress,*pRecupLoadAddProgress;

typedef struct tagRecupLoadAddProgressResult
{	
	int		iSize;
	int     iProgress;               //The value ranges from 0 to 100, and is -1000: The file fails to be uploaded
}RecupLoadAddProgressResult,*pRecupLoadAddProgressResult;

typedef struct tagRecupLoadAddDelParam
{	
	int				iSize;
	int				iChannelNo;				//0~n-1, main stream video; n~2n-1, substream video
	NVS_FILE_TIME	tStartTime; 			//Recording start time
	NVS_FILE_TIME	tStopTime; 				//End of recording time
	char			cFileName[LEN_256];		//File name on the device
}RecupLoadAddDelParam,*pRecupLoadAddDelParam;

typedef struct tagRecupLoadAddDelResult
{	
	int				iSize;
	int				iChannelNo;            //0~n-1, main stream video; n~2n-1, substream video
	int				iRetCode;              //0: success, <0: failure
}RecupLoadAddDelResult,*pRecupLoadAddDelResult;

#define VIDEO_MOSAIC_AREA			4	// mosaic occlusion area number
typedef struct tagMosaicAreaInfo 
{
	int iAreaNo;
	int iEnable;	//0--Enable 1--Unenable
	int iLevel;		//Mosaic Level 0~100
	int iLeft;		//Ten thousandth ratio coordinate 0-10000  
	int iTop;		//Ten thousandth ratio coordinate 0-10000 
	int iWidth;		//Ten thousandth ratio coordinate 0-10000 
	int iHeight;	//Ten thousandth ratio coordinate 0-10000 
}MosaicAreaInfo, *pMosaicAreaInfo;

#define MAX_VO_DEV_NUM 4
typedef struct tagVCMosaicGet
{
	int iVoDevId;// 0-Reserve (Default:VC) 1-VGA/HDMI0, 2-HDMI1, 3-VC
	int iAreaNum;//Area number 0~4
	MosaicAreaInfo	stAreaInfo[VIDEO_MOSAIC_AREA];
}VCMosaicParaGet,*pVCMosaicParaGet;

typedef struct tagVCMosaicSet
{
	int iVoDevId;	// 0-Reserve (Default:VC) 1-VGA/HDMI0, 2-HDMI1, 3-VC
	MosaicAreaInfo	stAreaInfo;
}VCMosaicParaSet,*pVCMosaicParaSet;

//Vehicle alarm parameter structure for motion detection
typedef struct tagMotionDetectCarParam
{
	int	iEnable;				//Enable
}MotionDetectCarParam, *pMotionDetectCarParam;

typedef struct tagCheckDiskFile
{
	int iSize;							//size
	char cFilePath[LEN_256];			//file path (utf-8 format)
	unsigned long long ullFileSize;		//file size (Byte)
	char cFileMD5[LEN_64];				//file MD5 string (Case insensitive)
}CheckDiskFile, *pDiskFileInfoCheck;

typedef struct tagCheckDiskFileResponse
{
	int iSize;							//size
	char cFilePath[LEN_256];			//file path (utf-8 format)
	int iResult;						//0:he check is being performed;1:Success;-1:The file length is inconrrect;-2:indicates that the MD5 check code is incorrect;-3:Exceeds the maximum number of check tasks;-4:The file does not exist.
}CheckDiskFileResponse, *pCheckDiskFileResponse;

typedef struct tagCheckDiskFileProgress
{
	int iSize;							//size
	char cFilePath[LEN_256];			//file path (utf-8 format)
	int iResult;						//0:he check is being performed;1:Success;-1:The file length is inconrrect;-2:indicates that the MD5 check code is incorrect;-3:Exceeds the maximum number of check tasks;-4:The file does not exist.
	int iProgress;						//Test progress value range:[0-100]
}CheckDiskFileProgress, *pCheckDiskFileProgress;

#define STATIC_MOSAIC_NUM_MAX	8
#define MOSAIC_POINTS_NUM_MAX	8
typedef struct tagStaticMosaicPara
{
	int iID;											//Region ID
	int iPointNum;										//Real points
	TPoint tPoints[MOSAIC_POINTS_NUM_MAX];				//Points of mosaic
}StaticMosaicPara;

typedef struct tagXmlStaticMosaicParaList
{
	int iMosaicNum;										//Reeal of Mosaics
	StaticMosaicPara tMosaics[STATIC_MOSAIC_NUM_MAX];	//Information of mosaic
}XmlStaticMosaicParaList;


typedef struct tagEVACapacityPara
{
    int     iCoefficient;         //conversion factor
    int     iEvacylinder;           //Evaporation cylinder diameter
    int     iOverflow;		    //Overflow tube diameter
    int     iSnapEnable;        //Snap Enable
    int     iEvapInterval;          //Evaporation reporting interval unit: minutes, range: 1-1440
    int     iInjectionStart;          //The threshold range for starting water injection in the evaporation pool is 1~10000000, in units of 0.1 millimeters (mm). The threshold for starting water injection should be lower than the threshold for stopping water injection (iInjectionEnd)
    int     iInjectionEnd;          //The threshold range for stopping water injection in the evaporation pool is 1~10000000, in units of 0.1 millimeters (mm). The threshold for stopping water injection should be higher than the threshold for starting water injection (iInjectionStart)
    int     iInjectionTimeout;          //The duration of excessive water injection in the evaporation tank is in minutes, with a range of 1-30. It is used for abnormal alarm "35. Abnormal water injection in the evaporation tank"
    int     iEvapExceptionThreshold;          //Evaporation abnormal threshold range: 1~10000000, unit: 0.1 millimeters (mm), used for abnormal alarm "37. Evaporation data sudden abnormality"
    int     iStartTime;             //The start time of evaporation rate statistics is "bit24-bit31: when it is 1, it indicates that the start time of statistics is valid; when it is 0, it is invalid; bit16-bit23: start hour; bit15-bit8: start minute; bit7-bit0: start second"
    int     iEvapFilterEnable;          //Evaporative capacity debounce filtration enables 0-retention, 1-enable, 2-disable
    int     iEvapFilterLevel;           //Evaporation capacity anti vibration filtering level 0-retention, 1-5 levels
    int     iEvapFilterTime;            //Evaporation capacity debounce filtering time 0-retention, 1-300, unit: milliseconds

}EVACapacityPara,*pEVACapacityPara;

typedef struct tagCheckVodFile
{
	char				cFileName[LEN_256];		//This parameter is for reuse.
												//1. When downloading by time period, the content of this parameter is: "TM: Start time: End time: Channel number"
												//The time is an integer, calculated in seconds from 00:00:00 on January 1st, 1970, and the local time is not UTC time;
												//Channel numbers ranging from 0 to n-1 indicate the main stream recording; N~2 N-1 represents sub stream recording.
												//2. When downloading by file, the content of this parameter is the recording file name.
	unsigned long long ullFileSize;				//File size (Byte)
	int                iVerifyMode;				//Verification method 0: reserved; 1: Interval MD5 verification
	char			   cVerifyCode[LEN_256];	//Verification code: up to 256 characters
												//When iVerifyMode=1, it represents the interval MD5 checksum value, which is fixed to 32 characters and is not case sensitive.
}CheckVodFile, *pCheckVodFile;

typedef struct tagCheckVodTimeSpan
{
	int				   iChannelNO;			//Channel number
	int				   iStreamNo;			//Stream NO
	NVS_FILE_TIME	   tTimeBegin;			//Start time
	NVS_FILE_TIME	   tTimeEnd;			//End time

	unsigned long long ullFileSize;				//File size (Byte)
	int                iVerifyMode;				//Verification method 0: reserved; 1: Interval MD5 verification
	char			   cVerifyCode[LEN_256];	//Verification code: up to 256 characters
												//When iVerifyMode=1, it represents the interval MD5 checksum value, which is fixed to 32 characters and is not case sensitive.
}CheckVodTimeSpan, *pCheckVodTimeSpan;

typedef struct tagCheckVodFileResponse
{
	int				   iType;                       //0:file check result  1:timespan checkresult
	char			   cFileName[LEN_256];			//vod filename 

	int				   iChannelNo;				//timespan Channel number
	int				   iStreamNo;				//timespan Stream NO
	NVS_FILE_TIME	   tTimeBegin;				//timespan Start time
	NVS_FILE_TIME	   tTimeEnd;				//timespan End time
										
	int iResult;						//Verification result 0, currently being verified, progress can be seen in iProgress;
										//1. Success- 1. The length is incorrect- 2. The verification code is incorrect- 3. Exceeding the maximum number of verification tasks (the device supports a maximum of 5 tasks in parallel and needs to restart the request)- 4. The file does not exist- 5. Unsupported verification method
	int iProgress;						//Inspection progress value range: [0-100]
}CheckVodFileResponse, *pCheckVodFileResponse;

#define MAX_DZTRANS_PARA_COUNT		32
typedef struct tagDzTransparentPara
{
	int		iSize;											//Output parameters: struct size,sizeof(DzTransparentPara), asynchronous callback message usage
	int		iChanNo;										//Input parameters: channel number, [0~number of channels -1] - forward to ipc, 0x7fffffff-nvr for local processing
	int		iParaType;										//Input and output parameters: parameter type, negotiated and developed by platform software and embedded devices
	int		iParaCount;										//Input and output parameters: number of parameters, value range[0, MAX_DZTRANS_PARA_COUNT]
	char	cDzParam[MAX_DZTRANS_PARA_COUNT][LEN_128];		//Input and output parameters: negotiated and developed by platform software and embedded devices
} DzTransparentPara, *pDzTransparentPara;

typedef struct tagFaceLibClearPara
{
	int			iSize;					//size
	int			iChan;					//Channel number
	int			iLibKey;				//Key value with face library (iLibKey>0)
	char		cLibUUID[LEN_UUID];		//The ID of the facial database on the platform (not empty, please refer to this field)
}FaceLibClearPara, *pFaceLibClearPara;


typedef struct tagNetCheckPara
{
    char        cCheckAddr[LEN_64];     //The detection address supports IPV4, IPV6, and domain names; The length limit is 63 characters;
    int         iCheckPackSize;         //Ping packet size 64-65500
    int         iCheckPackNum;          //Ping packet count 1-16
}NetCheckPara,*pNetCheckPara;

typedef struct tagNetCheckResult
{
    int         iReachable;             //Is the network reachable? State 0: reachable, 1: unreachable
    int         iDelayTime;             //Delay time unit in milliseconds (ms)
    int         iLossRate;              //The packet loss rate is 0-100, and a value of 50 indicates a packet loss rate of 50%; If unreachable, the packet loss rate is 100;
}NetCheckResult,*pNetCheckResult;

typedef struct tagQueryDiskRecordPara
{
	int iSize; 	// size
	int iDiskNo; // Disk number
}QueryDiskRecordPara, *pQueryDiskRecordPara;

//The device can report up to 20 messages to the SDK at a time, and the SDK will receive them before returning them to the application layer
#define ONCE_REPORT_COUNT_MAX 20
typedef struct tagQueryDiskRecordParaResult
{
	int 	iSize;	// size
	int 	iDiskNo;	// Disk number
	int 	iTotal;	// Total number of entries
	/*-1: Other errors
	-2: The disk is not available
	-3. Disk read and write errors
	-4: Disk not formatted
	-5: Disk number error*/
	
	int 	iCurrentCount; // The number of reports this time
	char 	cDiskRecordData[LEN_512][LEN_256];  // Channel data, supports up to 1024 pieces of data, with a maximum of 256 bytes per piece of data
	/*
	Format: "Channel number, start time, end time"
	Channel number: 0~n-1, main stream recording query; N~2n-1, sub stream recording query
	Starting time: UTC time
	End time: UTC time
	*/
}QueryDiskRecordParaResult, *pQueryDiskRecordParaResult;

#define WIFI_PWDSNUM_0_ADAPTATIVE		0	//Password Number Adaptation
#define	WIFI_PWDSNUM_1_TKIP				1	//Password Number TKIP
#define	WIFI_PWDSNUM_2_AES				2	//Password Number AES
typedef struct tagOnceCfgWifiPara
{
	char	cEssId[LEN_64];				//Router identification, router hotspot name, actual device usage limit of 32 characters
	char	cEncryption[LEN_32];		//Encryption, none open network, WEP, WPA-PSK, WPA2-PSK, auto adaptive, actual device usage limit of 16 characters
	char	cWifiKeyType[LEN_32];		//Password format type, hex, ascii, auto adaptive, actual device length limit of 16 characters
	char	cWifiConPwd[LEN_256];		//Router connection password, actual device usage limit of 128 characters
	int		iWifiKeyNum;				//Password number: 0- Adaptive, 1- TKIP, 2- AES
} OnceCfgWifiPara, *pOnceCfgWifiPara;

#define ONCE_CFGWIFI_RET_RESERVE			0	//One click configuration WIFI result reservation
#define ONCE_CFGWIFI_RET_SUCCESS			1	//One click configuration WIFI result success
#define ONCE_CFGWIFI_RET_SETPARAFAIL		2	//One click configuration WIFI result set wifi para fail
#define ONCE_CFGWIFI_RET_MODIFYPWDFAIL		3	//One click configuration WIFI result modify password fail
#define ONCE_CFGWIFI_RET_STARTP2PFALI		4	//One click configuration WIFI result start p2p fail
#define ONCE_CFGWIFI_RET_NOTSUPPORT			5	//One click configuration WIFI result not support
typedef struct tagOnceCfgWifiResult
{
	int		iResult;					//One click configuration of WIFI parameters results in error codes:
										//0-reserved, 1-successful, 2-failed to set WIFI parameters, 3-failed to start P2P, 4-current function not supported, <0-protocol processing failed
} OnceCfgWifiResult, *pOnceCfgWifiResult;

typedef struct tagUtcTimePara
{
	int		iSize; 		//size
	int		iTimeZone;	//the current time zone being used
						//[Hour Time Zone]88-113In the real time zone+100, for example, in Greenwich GMT+0 time zone, 100 is issued, and in China in GMT+8 time zone, 108 is issued; But the range presented to users should be -12 to +13
						//[Non hourly time zone] 8800~11400, which is based on the HHMM representation of the real time zone and+10000. For example, in the GMT+05:45 time zone, 10545 (=10000+0545) is issued; For example, in the GMT-6:30 time zone, 9370 (=10000-0630) is issued
	int		iUtcTime;	//The UTC time of the current time, the number of seconds passed from 1970 to 1-1- UTC time
	int		iTimeMs;	//The millisecond bit value of the current time, accurate to milliseconds, with a value range of 0-999
} UtcTimePara, *pUtcTimePara;

//Disk expansion information							
typedef struct tagDiskInfoRealTime
{
	int				iSize;
	int				iDiskNo;//Disk 1 no
	char			cDiskName[LEN_32];//Disk 1 name
}DiskInfoRealTime, *pDiskInfoRealTime;

typedef struct tagDiskInfosRealTimeArr
{
	int					iSize;
	int					iDiskNum;
	DiskInfoRealTime		tDiskInfos[DISK_NUM_MAX]; 
}DiskInfosRealTimeArr, *pDiskInfosRealTimeArr;

//Dual user authentication structure(ZXYHDZ)
typedef struct tagDualUsersAuthentication
{
	char cUserName[LEN_16];//User name
	char cPassword[LEN_16];//password
	int iAuthCount;//Authentication times
	int iSourceCode;//The serial number in the code is returned after the first authentication is successful. When iIdentifyCount is 1, 0 is passed by default. If iIdentifyCount is used, the serial number ranges from 10000 to 30000.
}DualUsersAuthentication, *pDualUsersAuthentication;

typedef struct tagDualUsersAuthenticationResult
{
	int iAuthCount;// Dual user authentication, 1: first authentication 2: second authentication Other: invalid value
	int iResult;//0: succeeded 1: The user name or password is incorrect 2: the same user name is used to log in 3: the admin user is not used to log in 4: authentication times out 5: unknown error
	int iSourceCode;//The serial number in the code is returned after the first authentication is successful. When iIdentifyCount is 1, 0 is passed by default. If iIdentifyCount is used, the serial number ranges from 10000 to 30000.
	char cSessionID[LEN_32];//VOD on demand, when downloading videos/pictures or VOD, CONNECT use, the length does not exceed 32 bytes, including \0
}DualUsersAuthenticationResult, *pDualUsersAuthenticationResult;

typedef struct tagDualUsersAuthSession
{
	int iSize;
	char cSessionID[LEN_32];//VOD on demand, when downloading videos/pictures or VOD, CONNECT use, the length does not exceed 32 bytes, including \0
}DualUsersAuthSession, *pDualUsersAuthSession;

typedef struct tagElecPTZFPosResult
{
	int		iChannelNo;		//Channel number
	int		iType;			//Data setting/acquisition type, 0-PT obtained by angle, ZF obtained by motor step number	
	int		iReturn;		//Operation return value, 0- successful, -1 failed
} ElecPTZFPosResult, *pElecPTZFPosResult;

typedef struct tagElecPTZFPosInfo
{
	int		iChannelNo;		//Channel number
	int		iType;			//Acquisition type, data acquisition type, 0-PT obtained by angle, ZF obtained by motor step number
	int		iPosP;			//Left and right positions, 0-36000 corresponds to 0-360 degrees
	int		iPosT;			//Up and down positions, 1000~19000 correspond to -90-90 degrees
	int		iPosZ;			//Multiplying steps, value range: 0~10000			
	int		iPosF;			//Focusing steps, value range: 0~10000
} ElecPTZFPosInfo, *pElecPTZFPosInfo;

#define DEVICE_LOGIN_REPORT			0		//Device login report
#define LIGHTWEIGHT_REALTIME_GET	1		//Lightweight protocol real-tem acquisition
typedef struct tagIndustryPlatformTagInfo
{
	int             				iSize;							//Size
	int								iGetMode;						//Acquisition mode, 0-device login report, form memery of sdk 1-lightweight protocol real-tem acquisition
	char             				cModuleID[128];				//moudel ID
}IndustryPlatformTagInfo, *pIndustryPlatformTagInfo;

//Definition of error code (negative number) for device active replenishment of video recording
#define DEV_RECSUPP_ERRCODE_10		-10		//cMissionID does not match the current task
#define DEV_RECSUPP_ERRCODE_1000	-1000	//cMissionID is NULL 
#define DEV_RECSUPP_ERRCODE_1001	-1001	//Protocol iNvrChannelNo field error
#define DEV_RECSUPP_ERRCODE_1002	-1002	//Protocol llStartTime is less than llStopTime or the interval between llStartTime and llStopTime is greater than 3600 or 2678400 seconds
#define DEV_RECSUPP_ERRCODE_1003	-1003	//No available disks
#define DEV_RECSUPP_ERRCODE_1004	-1004	//Burning in progress, try again later
#define DEV_RECSUPP_ERRCODE_1005	-1005	//Rebuilding index, retry later
#define DEV_RECSUPP_ERRCODE_1006	-1006	//Hot backup upload in progress, retry later
#define DEV_RECSUPP_ERRCODE_1007	-1007	//Supplement in progress, retry later
#define DEV_RECSUPP_ERRCODE_1008	-1008	//Copy the base image, try again later
#define DEV_RECSUPP_ERRCODE_1009	-1009	//Format in progress, try again later
#define DEV_RECSUPP_ERRCODE_1010	-1010	//Hot swappable, retry later
#define DEV_RECSUPP_ERRCODE_1011	-1011	//Storage error
#define DEV_RECSUPP_ERRCODE_1012	-1012	//CURL resource is currently in use
#define DEV_RECSUPP_ERRCODE_1013	-1013	//CURL download error
#define DEV_RECSUPP_ERRCODE_1014	-1014	//CURL internal error
#define DEV_RECSUPP_ERRCODE_1015	-1015	//CURL internal error
#define DEV_RECSUPP_ERRCODE_1016	-1016	//CURL internal error
#define DEV_RECSUPP_ERRCODE_1017	-1017	//Progress retrieval error
#define DEV_RECSUPP_ERRCODE_1018	-1018	//Query error
#define DEV_RECSUPP_ERRCODE_1019	-1019	//MD5 comparison error
//-1020~-1127: Internal error
#define DEV_RECSUPP_ERRCODE_1124	-1124	//The MD5 length of the server is insufficient
#define DEV_RECSUPP_ERRCODE_1128	-1128	//Other tasks are running
#define DEV_RECSUPP_ERRCODE_1129	-1129	//The number of tasks exceeds the limit
#define DEV_RECSUPP_ERRCODE_1130	-1130	//Video file size exceeds limit (MP4 file size exceeds 6GB)

typedef struct tagRecordSupplementPara
{
	int			iSize;					//Structure size
	char		cMissionID[LEN_64];		//The ID number of this replenishment task
	int			iHttpSvrChannelNo;		//The channel number for server recording, 0~n-1, for main stream recording; n~2n-1, Secondary stream recording
	long long	llStartTime;			//Recording start time, UTC time
	long long	llStopTime;				//Recording stop time, UTC time
	int			iFileType;				//Type of video download: 0- All files are not differentiated by type 1- Timed recording 3- Alarm recording 7- Manual recording
	char		cMsIp[LEN_16];			//http vodsvr service IPv4 address
	int			iMsPort;				//http vodsvr service provision port
	char		cCmdType[LEN_64];		//Command type, download recording type is download
	char		cMsId[LEN_256];			//Login middleware ID, character set UTF-8 encoding
	char		cMsSupId[LEN_256];		//The middleware ID where the host is located, character set UTF-8 encoding
	char		cClientMsId[LEN_256];	//The middleware ID that can be accessed by the login end, character set UTF-8 encoding
	char		cClientMsIp[LEN_16];	//Middleware IP that can be accessed by the login end
	int			iClientMsPort;			//Middleware ports that can be accessed by the login end
	char		cHostId[LEN_256];		//Host ID, character set UTF-8 encoding
	char		cAliasName[LEN_256];	//Record alias, character set UTF-8 encoding
	int			iDiskGrpNo;				//Supplement disk group number, 0~maximum disk group number supported by the device -1
} RecordSupplementPara, *pRecordSupplementPara;

typedef struct tagRecordSupplementResult
{
	int			iSize;					//Structure size
	char		cMissionID[LEN_64];		//The ID number of this replenishment task
	int			iChannelNo;				//0~n-1: Main stream recording；n~2n-1: Secondary stream recording
	int			iRetCode;				//0- Success, other definition of error code (negative number) for device 
} RecordSupplementResult, *pRecordSupplementResult;

typedef struct tagRecordSupplementProgress
{
	int			iSize;					//Structure size
	char		cMissionID[LEN_64];		//The ID number of this replenishment task
	int			iProgress;				//0-100: Percentage of normal execution, other definition of error code (negative number) for device 
	int			iState;					//MissionState:	0：Reserved, not used
											//bit0：Server recording time is discontinuous
											//bit1：Attempt to reconnect to the server
											//bit2: Task paused
	long long	llLastStopTime;			//The end time of the last recorded video that was successfully replenished, UTC time, is valid when the control command iCtrl is stopped or paused
} RecordSupplementProgress, *pRecordSupplementProgress;

typedef struct tagRecordChnAliasName
{
	int			iSize;					//Structure size
	int			iChanNo;				//Channel number
	char		cAliasName[LEN_256];	//alias name, character set UTF-8 encoding
} RecordChnAliasName, *pRecordChnAliasName;

#define MAX_ONCE_RECORD_CHNCOUNT	5
typedef struct tagRecordChnAliasNameArr
{
	int					iSize;			//Structure size
	int					iChnCount;		//Number of recording channels, with a maximum of 5 recording channels configured at a time
	int					iSizeOfRecordChnAliasName;	//sizeof(RecordChnAliasName)
	RecordChnAliasName	tChnArr[MAX_ONCE_RECORD_CHNCOUNT];
} RecordChnAliasNameArr, *pRecordChnAliasNameArr;
typedef struct tagGetAllRecordChnAliasName
{
	int					iSize;						//Structure size
	int					iAllChnCount;				//The total number of recording channels, up to MAX_TOTAL_CHANNEL_NUM=128 channels supported
	int					iSizeOfRecordChnAliasName;	//Structure RecordChnAliasName Size
	RecordChnAliasName	tAllChnArr[MAX_TOTAL_CHANNEL_NUM];
} GetAllRecordChnAliasName, *pGetAllRecordChnAliasName;

typedef struct tagNVRDevNetResources
{
	int					iChannelAccess;			//Digital channel access, unit Mb
	int					iRemotePreview;			//Remote preview, unit Mb
	int					iRemoteDownload;		//Remote playback or download, unit Mb
	int					iReceivRemain;			//Access remaining, unit Mb
	int					iSendRemain;			//Forwarding remaining, unit Mb
} NVRDevNetResources, *pNVRDevNetResources;

#define ALARM_VIDEO_STOP	0		//Stop Alarm Video
#define ALARM_VIDEO_START	1		//Start Alarm Video
typedef struct tagK200StartStopAlarm
{
	int			iSize;					//Structure size
	int			iChannelNo;				//Channel number
	int			iAlarmType;				//Alarm type
	int			iCMD;					//Command, 1:start,2:stop
} K200StartStopAlarm, *pK200StartStopAlarm;

typedef struct tagK200AlarmPara
{
	int			iChannelNo;				//Channel number
	int			iAlarmType;				//Alarm type
	int			iCMD;					//Command, 1:start,2:stop
	int			iRes;					//return value, 0:success,1:fail
} K200AlarmPara, *pK200AlarmPara;

#define MAX_DETECT_TARGET_AREA_NUM			 11

typedef struct tagVCAParaTarget
{
	int					iChannelNo;			
	int					iDevType;				//0-IPC，1-NVR
	int					iRuleID;				//rule ID(0~7)
	int					iSceneID;				//scene ID(0~15)
	int					iValid;					//event valid, 0:invalid,1:valid
	int					iSensitivity;           //Sensitivity,value range : [0, 10]
	int					iRegionNum;				//Check the total number of rule areas,value range : [0, 10]
	vca_TPolygonEx		stPoints[MAX_DETECT_TARGET_AREA_NUM];			//The number of vertices of the polygon area and coordinate
}VCAParaTarget, *pVCAParaTarget;

typedef struct tagTargetParaSwitch
{
	int			iChannelNo;				//Channel number
	int			iEnable;				//switch
}TargetParaSwitch, *pTargetParaSwitch;

typedef struct tagTargetParaSwitchResult
{
	int			iChannelNo;				//Channel number
	int			iEnable;				//switch
	int			iResult;				//result
}TargetParaSwitchResult, *pTargetParaSwitchResult;

typedef struct tagTargetQueryResult
{
	int			iSize;
	int			iChannelNo;					//Channel number
	int			iGroupNO;					//Group number
	int			iGroupDataCnt;				//The total number of data in a single group is N, with a value range of [0,64]
	int			iDataNo;					//Data Number 1, Value Range: [1, N]
	int			iTgtId;						//Target ID, algorithm outputs target ID
	int			iTgtType;					//Target type, 0- unknown, 1- pedestrian, 2- object, 3- motor vehicle, 4- target
	int			iTgtScore;					//Target score, value range: [0100], algorithm output actual value * 100
	int			iPosX1;						//X coordinate in the upper left corner
	int			iPosY1;						//Y coordinate in the upper left corner
	int			iPosX2;						//X coordinate in the bottom right corner
	int			iPosY2;						//Y coordinate in the bottom right corner
	long long	llCurrentTime;				//The time the target appears
	int			iCurrentMsTime;				//The time the target appears - Ms
}TargetQueryResult, *pTargetQueryResult;

#define REC_SUPP_CTRL_STOP			1	//Video recording supplement stopped
#define REC_SUPP_CTRL_PAUSE			2	//Video supplementary recording paused
#define REC_SUPP_CTRL_REINSTATE		3	//Recording and re recording
typedef struct tagDevReplayRecordFile
{
	char		cMissionID[LEN_64];			//TaskId, No more than 64 bytes, including'\0'
	int			iCtrl;						//Control command, 1:stop
	int			iRetCode;					//0：Success, other definition of error code (negative number) for device 
	long long	llLastStopTime;				//The end time of the last recorded video that was successfully replenished, UTC time, is valid when the control command iCtrl is stopped or paused
} DevReplayRecordFile, *pDevReplayRecordFile;

typedef struct tagRecSuppTaskPara
{
	char		cMissionID[LEN_64];			//Task ID, for this replenishment task ID number, not exceeding 64 bytes, including \ 0
	int			iTaskState;					//Control task status: 1. Stopping 2. Pausing 3. Executing
} RecSuppTaskPara, *pRecSuppTaskPara;
#define MAX_REC_SUPP_TASK_COUNT		8
typedef struct tagRecSuppTaskList
{
	int					iSize;									//Structure size
	int					iTaskCount;								//Number of equipment replenishment recording tasks
	int					iSizeOfRecSuppTaskPara;					//sizeof(RecSuppTaskPara)		
	RecSuppTaskPara		tTaskArr[MAX_REC_SUPP_TASK_COUNT];		//List of equipment replenishment recording tasks
} RecSuppTaskList, *pRecSuppTaskList;

typedef struct tagIrrReceiverMSG
{
	int			iControl;				//Operation type:0 Retain、1 Add、2 Edit、3Delete
	int			iPeopleId;				//Contact number: 1~101
	char		cName[LEN_64];			//Contact name: UTF-8 encodeed < 64Bytes
	char		cPhoneNumber[LEN_64];	//Contact number: UTF-8 encodeed < 64Bytes
	int			iType;					//Contact Operations: (bit-wise usage): 0 Disabled, 1 Enabled
}IrrReceiverMSG, *pIrrReceiverMSG;

typedef struct tagIrrReceiverMSGResult
{
	int			iControl;				//Operation type:0 Retain、1 Add、2 Edit、3Delet
	int			iResult;				//Result code
	int			iPeopleId;				//Contact number: 1~101
	char		cName[LEN_64];			//Contact name: UTF-8 encodeed < 64Bytes
	char		cPhoneNumber[LEN_64];	//Contact number: UTF-8 encodeed < 64Bytes
	int			iType;					//Contact Operations: (bit-wise usage): 0 Disabled, 1 Enabled
}IrrReceiverMSGResult, *pIrrReceiverMSGResult;

typedef struct tagIrrReceiverMSGGet
{
	int			iPageNo;				//PageNo>=0
	int			iPageSize;				//PageSize>=0 max 20
	int			iPeopleIdStart;			//Contact start Id:1～101
}IrrReceiverMSGGet, *pIrrReceiverMSGGet;

typedef struct tagIrrReceiverMSGGetResult
{
	int			iTotal;					//Total enbtries,iTotal>=0
	int			iPageNo;				//PageNo:iPageNo>=0
	int			iPageSize;				//Per page size:iPageSize>=0 max 20
	int			iIndex;					//Page index,iIndex>=0
	int			iPeopleId;				//Contact number,1～101
	char		cName[LEN_64];			//Contact Name ,UTF-8 encodeed < 64Bytes
	char		cPhoneNumber[LEN_64];	//Contact Number,UTF-8 encodeed < 64Bytes
	int			iType;	
}IrrReceiverMSGGetResult, *pIrrReceiverMSGGetResult; 

typedef struct tagIrrReceiverCommonMSG
{
	int iPlayAudioCount;				//Voice broadcast count 1~5
}IrrReceiverCommonMSG, *pIrrReceiverCommonMSG;

#define MAX_QUERY_PAGE_COUNT					20
typedef struct tagIrrReceiverMSGGetResultArr
{
	IrrReceiverMSGGetResult tIrrReceiverMSGGetResult[MAX_QUERY_PAGE_COUNT];
}IrrReceiverMSGGetResultArr, *pIrrReceiverMSGGetResultArr;

typedef struct tagTHMScreenDataCorrect
{
	int iType;		//Sensor Type
	int iValue;		//Adjusted Value
}THMScreenDataCorrect, *pTHMScreenDataCorrect;

typedef struct tagTHMScreenSystem
{
	int iScreenBright;		//ScreenBright
	int iSwitchCtrl;		//SwicthCtrl
}THMScreenSystem, *pTHMScreenSystem;

typedef struct tagGaugeCalibCheckData
{
    int			iSceneId;				//Scene numbers 0~31 (default uses 0~15)
    int			iRuleID;				//Rule ID (reserved) 0~15 (default use 0)
    int			iGaugeType;				//Water gauge type 0- Retain 1- Wide gauge, new gauge 2- Narrow gauge, old gauge (note corresponding algorithm conversion) 3- Special water gauge, supports self calibration 4- Square water gauge, supports self calibration (only for water depth algorithm) 5- Pile water gauge, supports self calibration 6- No water gauge 7- Virtual water gauge 8- Pile water gauge (longitudinal relay) 9- No water gauge (longitudinal relay) 10- Step water gauge (supports different specifications and lengths)
    int			iGaugeGroupId;			//Water gauge group number 1-30 (corresponding to iGaugeId of VCA * GAUGEINFO protocol)
    int			iGaugeCalibId;			//Number 1-20 for each calibration preset position of the water gauge
    int         iGaugeValue;            //Video center point water gauge reading range: -10000000~10000000, unit: mm
	int			iAngleValue;			//Tiltmeter angle "Tiltmeter angle multiplied by 10000, in degrees, actual range 0-360, software value divided by 10000.0 converted to float"
    int         iReferNum;              //Number of calibration points 0~10
    VCA_GaugeInfoPoint		tReferPoint[MAX_GAUGEINFO_NUM];//The coordinate parameter is ten thousandths of the contact name, encoded in UTF-8, with a maximum length of 64 characters
}GaugeCalibCheckData, *pGaugeCalibCheckData; 
typedef struct tagGaugeCalibCheckGet
{
    int			iSceneId;				//Scene numbers 0~31 (default uses 0~15)
    int			iRuleID;				//Rule ID (reserved) 0~15 (default use 0)
    int			iGaugeType;				//Water gauge type 0- Retain 1- Wide gauge, new gauge 2- Narrow gauge, old gauge (note corresponding algorithm conversion) 3- Special water gauge, supports self calibration 4- Square water gauge, supports self calibration (only for water depth algorithm) 5- Pile water gauge, supports self calibration 6- No water gauge 7- Virtual water gauge 8- Pile water gauge (longitudinal relay) 9- No water gauge (longitudinal relay) 10- Step water gauge (supports different specifications and lengths)
    int			iGaugeGroupId;			//Water gauge group number 1-30 (corresponding to iGaugeId of VCA * GAUGEINFO protocol)
}GaugeCalibCheckGet, *pGaugeCalibCheckGet; 
typedef struct tagGaugeCalibCheckResult
{
    int			iSceneId;				//Scene numbers 0~31 (default uses 0~15)
    int			iRuleID;				//Rule ID (reserved) 0~15 (default use 0)
    int			iGaugeType;				//Water gauge type 0- Retain 1- Wide gauge, new gauge 2- Narrow gauge, old gauge (note corresponding algorithm conversion) 3- Special water gauge, supports self calibration 4- Square water gauge, supports self calibration (only for water depth algorithm) 5- Pile water gauge, supports self calibration 6- No water gauge 7- Virtual water gauge 8- Pile water gauge (longitudinal relay) 9- No water gauge (longitudinal relay) 10- Step water gauge (supports different specifications and lengths)
    int			iGaugeGroupId;			//Water gauge group number 1-30 (corresponding to iGaugeId of VCA * GAUGEINFO protocol)
    int			iResult;			    //Query operation result: '0' indicates that all calibration parameters have been verified as qualified
                                        //-1. Incomplete calibration parameter data
                                        //>0 is the number of preset position serial numbers returned for incorrect water gauge calibration
    int         iGaugeCalibId;          //Number "1-20" for each set of calibration preset positions on the water gauge
                                        //When iGaugeType=9, the maximum value of the serial number range is taken as "0x9: Intelligent Analysis -133, the water level algorithm supports the number of waterless rulers (longitudinal relay)"
                                        //When iGaugeType=10, the maximum value of the serial number range is taken as "0x9: Intelligent Analysis -148". The water level algorithm supports the number of sets of stepped water gauges (of different specifications and lengths)
    int         iCalibIdResult;         //The calibration preset position center point water gauge reading verification result for this group shows that "0" is an incorrect setting for the center point water gauge reading
                                        //The reading parameter of the water gauge at the center point is too small
                                        //The reading parameter of the water gauge at the center point of 2 is too large
    int         iReferNum;              //The coordinate parameter is ten thousandths of the contact name, encoded in UTF-8, with a maximum length of 64 characters
    int         iReferPointResult[MAX_GAUGEINFO_NUM];    //Calibration point verification result '1' indicates that there are less than 2 calibration points
                                                        //The deviation of the calibration point coordinates in the image is too large
                                                        //2 indicates that the deviation of the calibration point is too large
}GaugeCalibCheckResult, *pGaugeCalibCheckResult; 
typedef struct tagMobileParam
{
	char	cTestIP[LEN_64];	//The IP address includes a maximum of 64 bytes for '/0' and currently only supports IPv4 addresses
	int		iOnoff;				//Can 0 be enabled or not, 1 can be enabled
	int		iNetType;			//The network type cannot be set, only 0 can be obtained, no network; 1. Wired network; 2. 4G network; 3. WIFI network				
	int		iRet;				//Return value 0 success, other failures
}MobileParam, *pMobileParam;

typedef struct tagRemoteAlarmState
{
	int			iSize;
	int			iChannelNo;
	int			iAlarmStatus;		//0-Retain 1-Alarm
	int			iParam1;
	int			iParam2;
	int			iParam3;
	char		cParam1[LEN_256];	//Maxnum of characters 256,Use UTF-8
	char		cParam2[LEN_256];	//Maxnum of characters 256,Use UTF-8
	char		cParam3[LEN_256];	//Maxnum of characters 256,Use UTF-8
}RemoteAlarmState, *pRemoteAlarmState; 

typedef struct tagRemoteAlarmResult
{
	int			iResult;		//0-Success，<0-fail
}RemoteAlarmResult, *pRemoteAlarmResult; 

typedef struct	tagEnableScheduleTimeRange
{
	int			iTimevaild;			//0-time period is invalid, 1-time period is valid
	char		cBeginTime[LEN_16]; //Time format 23:59:00 hour: minute: second, second value 00, range 00:00:00-23:59:00
	char		cEndTime[LEN_16];	//Time format 23:59:00 hour: minute: second, second value 00, range 00:00:00-23:59:00
}EnableScheduleTimeRange;		//This structure does not expand further

typedef struct tagXmlMaintainDemist
{
	int						iChannelNo;
	int						iEnable; //0: Turn off defogging 1: Turn on defogging
	EnableScheduleTimeRange tTimeSchedule[MAX_WEEK_DAYS+1][MAX_DEVLOWPOWER_DAYSCHEDULE_COUNT];	//MAX_WEEK_DAYS 0: Reserved 1: Monday 2: Tuesday ... 6: Saturday 7: Sunday
}XmlMaintainDemist;

typedef struct tagLanPriority
{
	int		iLanName;	//Network card type 1, wired network; 2. 4G network; 3. WIFI network
	int		iPriority;	//Priority 1-100,1 is the highest priority, and only 1 is set in this project. Adding this field is to facilitate future expansion
	int		iRet;		//Return value 0 success, other failures
}LanPriority, *pLanPriority;

#define MAX_CKD_SNCKCODE_LEN				256
#define MAX_ENCRYPT_PARAM					4
typedef struct tagCKDSecret
{
	int   iSize;
	int   iChannelNo;
	int   iParamLen;	//Total length of the encryption
	char  pcParam[MAX_CKD_SNCKCODE_LEN];	//encryptred string/
}CKDSecret,*pCKDSecret;

typedef struct tagCKDSecretResult
{
	int   iSize;
	int   iResult;  //set result,0-Success Other-fail
	int   iChannel;
}CKDSecretResult,*pCKDSecretResult;

// Disk group structureV2
#define	BIT_COUNTS_INT						32			//Indicates that an int has 32 bits
#define MAX_DISK_GROUPV2_NUM				16
#define DISK_GROUPV2_DISK_PARAM_NUM			2
#define DISK_GROUPV2_CHAN_PARAM_NUM			8
#define DISK_GROUP_ESATA_INDEX				10000
typedef struct
{
	unsigned int iGroupNo;										//GroupNo,16~31
	unsigned int uiDiskNO[DISK_GROUPV2_DISK_PARAM_NUM];			// DiskNo，Enable the function，bit0 Represent Disk0，bit1 Represent Disk1，Range0~23
	unsigned int uiChannelNO[DISK_GROUPV2_CHAN_PARAM_NUM];		//ChannelNO，The actual number of channels is enabled，The number of channels increases from small to large，The corresponding bit is also from low to high。
	unsigned int uiDiskEsata;									//10000，esata
}GROUPV2INFOARR;

typedef struct
{
	int				iGroupNum;											//Group Num, [1-16]
	int				iSize;												//GROUPV2INFOARR structure size
	GROUPV2INFOARR	GroupV2InfoArr[MAX_DISK_GROUPV2_NUM];				//Group info structure arrary
}DISK_GROUPV2;

#endif