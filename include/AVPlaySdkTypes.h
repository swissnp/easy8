#ifndef _AVPLAYSDK_TYPES_H_
#define _AVPLAYSDK_TYPES_H_

#include "GlobalTypes.h"

#ifdef __WIN__
#define PLAYHWND		HWND
#define PLAYHDC			HDC
#define SDKint64		__int64
#else
#define PLAYHWND		void*
#define PLAYHDC			void*
#define SDKint64		long long
#define UINT			unsigned int
#define DWORD			unsigned long
#define WM_USER			0xFFFF
#endif

#ifndef __cplusplus
#define bool			int
#endif

/*********************************************************************************************/
#define CALLING_CONVENTION			__cdecl
#define MAX_PLAYER_NUM				1024
#define MAX_SYC_GROUP_NUM			4				//Maximum Number Of Groups Played Back Synchronously
#define MAX_SYC_PLAYER_NUM			16				//Maximum Player Number for Synchronized Playback
#define MSG_PLAYSDKM4				(WM_USER+0x01FF)//Default Values For Playback Library Messages
/*********************************************************************************************/


/**********************************************************************************************
* Functional Macro Definition                                                                 
**********************************************************************************************/
#define	SAFE_CLOSE_THREAD(x) if (NULL != (x))	{WaitForSingleObject((x),INFINITE); CloseHandle((x)); (x) = NULL;}
#define	SAFE_CLOSE_HANDLE(x) if (NULL != (x))	{CloseHandle((x)); (x) = NULL;}
#define SAFE_DELETE(x)	if ((x) != NULL)	{delete (x); (x) = NULL;}
#define SAFE_FREE(x)	if ((x) != NULL)	{free((x)); (x) = NULL;}
#define SAFE_DELETE_ARRAY(x)	if ((x) != NULL)	{delete [] (x); (x) = NULL;}
#define SAFE_CLOSE_FILE(x) if ((x) != NULL)	{fclose((x)); (x) = NULL;}
/*********************************************************************************************/



/**********************************************************************************************
* Number of Show Video                                                                   
**********************************************************************************************/
#define	MAX_DRAW_NUM				8
/*********************************************************************************************/

/**********************************************************************************************
* Number of Voice Capture                                                                   
**********************************************************************************************/
#define	MAX_VOICE_CAPTURE_NUM		8
#define VOICE_CAPTURE_BASE			4096 //avoid old intrerface use id to start/stop voice
#define NVS_VOICE_CAPTURE			0 + VOICE_CAPTURE_BASE
#define ONVIF_VOICE_CAPTURE			1 + VOICE_CAPTURE_BASE
#define P2P_VOICE_CAPTURE			2 + VOICE_CAPTURE_BASE
/*********************************************************************************************/


/**********************************************************************************************
* List of LPARAM Parameter Values For Playback Library Messages                                                                     
**********************************************************************************************/
#define LPARAM_FILE_PLAY_END		0		//Play Finished
#define LPARAM_FILE_SEARCH_END		1		//Find The End Of The File
#define LPARAM_NEED_DECRYPT_KEY		2		//The Password Needs To Be Decrypted
#define LPARAM_DECRYPT_KEY_FAILED	3		//Decryption Password Error
#define LPARAM_DECRYPT_SUCCESS		4		//Decrypt Success
#define LPARAM_STREAM_SEARCH_END	5		//There Is No Data In The Stream Buffer
#define LPARAM_VOD_STREAM_END		6		//VOD File Stream Played Out
#define LPARAM_DIGITALWATERMARK_NOTMATCH	7	//digital watermark not match
#define LPARAM_VOD_SM3CHECK_FAILED	8		//HASH Check Failed
#define LPARAM_ENCRYPT_TO_NOTENCRPT 9		//From Encrypt to Not Encrypt

/*********************************************************************************************/

/**********************************************************************************************
* return value for encrypt frame                                                                      
**********************************************************************************************/
#define ENCRYPT_SUCCESS				0		// encrypt sucess
#define ENCRYPT_INVALID_PARAM		(-1)	// error param
#define ENCRYPT_KEY_NOT_READY		(-2)	// invalid key
#define ENCRYPT_FAILED				(-3)	// encrypt failed
/*********************************************************************************************/

/**********************************************************************************************
* Decrypt frame return value                                                                     
**********************************************************************************************/
#define DECRYPT_SUCCESS				0		//Decrypt Success
#define DECRYPT_INVALID_PARAM		(-1)	//Parameter Err
#define DECRYPT_KEY_NOT_READY		(-2)	//Not Set Decrypt Key
#define DECRYPT_FRAME_NOT_ENCRYPT	(-3)	//Frame Is Not Encrypt Frame
#define DECRYPT_FAILED				(-4)	//Frame Decrypt Failed
/*********************************************************************************************/


/**********************************************************************************************
* Record File                                                                       
**********************************************************************************************/
#define REC_FILE_TYPE_STOP			(-1)
#define REC_FILE_TYPE_NORMAL		0
#define REC_FILE_TYPE_AVI			1
#define REC_FILE_TYPE_ASF			2
#define REC_FILE_TYPE_AUDIO			3
#define REC_FILE_TYPE_WAV			4
#define REC_FILE_TYPE_MP3			5
#define REC_FILE_TYPE_ZFMP4         10
/*********************************************************************************************/


/**********************************************************************************************
* Player Control Code Used By TC_PlayerControl                                                             
**********************************************************************************************/
#define CTRL_VOD_SETOVERFLAG			0		//set vod play end flag
#define CTRL_VOD_CLEANBUFF				1		//clean vod buffer
#define CTRL_RESETDECODE				2		//resetdecode clean yuv
#define CTRL_RESVERSE_PLAY				3		//reverse play
#define CTRL_REGIST_USERDATA_NOTIFY		4		//regist usrdata notify
#define CTRL_REGIST_DRAW_NOTIFY			5		//regist draw notify
#define CTRL_REGIST_RAW_FRAME_NOTIFY	6		//regist rwa frame notify
#define CTRL_SEEK_BY_ABSTIME			7		//seek play by abs time
#define CTRL_SEEK_BY_RELATIVETIME		8		//seek play by Relative time
#define CTRL_REGIST_DRAW_YUV_NOTIFY		9		//regist draw yuv data notify
#define CTRL_GET_CUDA_INFO				10		//get cuda context
#define CTRL_DRAW_FACE_PARAM			11		//draw face ident rect
#define CTRL_DRAW_ON_HDC				12		//inner draw on HDC
#define CTRL_DRAW_TARGET_NOTIFY			13		//regist usrdata target notify
#define CTRL_REGIST_DRAW_V5				14		//regist drawFunc notify
#define CTRL_GET_VIDEOHEADER			15		//get video header:S_header
#define CTRL_FORBID_SHOW				16		//forbid show video
#define CTRL_GET_DRAW_PARAM				17		//get draw param
#define CTRL_SEEK_BY_TENTHOUSANDPERCENT   18    //seek play by ten thousand percent
#define CTRL_GETPLAYTIMEBYID			19		//getplay time byid
#define CTRL_GETPLAYTIMEBYFILE			20		//getplay time by file
#define CTRL_CAPTURE_IFRAME_YUV			21		//capture iframe yuv
#define CTRL_NEED_MANUAL_PLAY			22		//whether need call play by manual
#define CTRL_REGIST_PLAYER_MAIN_NOTIFY	23		//regist main notify
#define CTRL_CONFIG_CLIENT_CHARSET		24		//config local client charset
#define CTRL_VIDEO_ROTATE				25		//control video rotate
#define CTRL_VIDEO_COVER_PARA			26		//video cover param
#define CTRL_RESET_PLAYTIME				27		//reset playtime
#define CTRL_PRESET_GLOBALDECRYPTKEY	28		//Preset default global decryption key
#define CTRL_REG_VOICE_CAPTURE_CALLBACK	29		//regiser pcm  voice capture callback
#define CTRL_BLOCK_ADD_REF				30		//add ref to Dec Block
#define CTRL_BLOCK_RELEASE				31		//release ref to Dec Block
#define CTRL_BLOCK_GETBUFFER			32		//get Block buffer 
#define CTRL_REG_DEC_BLOCK_CALLBACK		33		//regiser decode block data
#define CTRL_SET_DISPLAY_REGION			34		//set display region, DZ functionnot supported
#define CTRL_GET_DISPLAY_REGION			35		//get display region, DZ functionnot supported
#define CTRL_WND_RESOLUTION_CHANGE		36		//show window resolution change, DZ functionnot supported
#define CTRL_GET_FILE_TYPE				37		//get sdv file type -1 is aov file
#define CTRL_GETPLAYTIME_RELATIVE		38		//get relative play time
#define CTRL_GET_BEGINEND_TIME			39
#define CTRL_GET_FRAMENO_DIFF			40      //get diff frame no
#define CTRL_QUERY_PLAYERID_BY_HWND		41      //query playerid by hwnd
#define CTRL_VIDEO_ROTATE_MIRROR		42		//control video rotate and mirror
#define CTRL_SET_MAX_USABLE_PLAYER_NUM	43		//set max usable players
#define CTRL_GET_MAX_USABLE_PLAYER_NUM	44		//get max usable players
#define CTRL_GET_USING_PLAYER_NUM		45      //get current have created players
/*********************************************************************************************/

/**********************************************************************************************
* Player Control Code Used By TC_GetFileInfo                                                             
**********************************************************************************************/
#define CMD_FILEINFO_HEADER			0		//get file header
#define CMD_FILEINFO_TYPE			1		//get file type

/*********************************************************************************************/

//CTRL_REGIST_USERDATA_NOTIFY
typedef struct tagUserDataNotify
{
	int iSize;
	DEVUSERDATA_NOTIFY pNotifyFun;
	void* pvUdata;
}UserDataNotify;

typedef struct tagRECTEx
{
	double		left;					//Proportion Of Original Video
	double		top;					//Proportion Of Original Video
	double		right;					//Proportion Of Original Video
	double		bottom;					//Proportion Of Original Video
}RECTEX, *PRECTEX;

typedef struct tagDrawParam
{
	PLAYHDC hDrawDc;
	unsigned int iTimeStamp;
	int iDcWidth;
	int iDcHeight;
	RECT rcShow;
	RECTEX rcSrc;
}DrawParam;
typedef void (*DRAW_NOTIFY_V4)(unsigned int _ulID, DrawParam* _ptDrawParam,  void* _iUser);
typedef int  (*DRAW_NOTIFY_V5)(unsigned int _ulID, void* _ptDraw, int _iSize, void* _pUser);
//CTRL_REGIST_DRAW_NOTIFY
typedef struct tagDrawNotify
{
	int iSize;
	DRAW_NOTIFY_V4 pNotifyFun;
	void* pvUdata;
}DrawNotify;

typedef struct tagDrawNotifyV5
{
	int iSize;
	DRAW_NOTIFY_V5  pDrawFun;
	void* pvUdata;
}DrawNotifyV5;

typedef struct tagYuvDataInfo
{
	unsigned char* pucYuvBuf;
	int iYuvBufLen;
	int iWidth;
	int iHeight;
	unsigned int uiTime;
	void* pvUsrData;
	int iYuvType;	//0-YV12,1-NV12
	int iYuvPitch;	
	int iPlayerID;
	struct tagYuvDataInfo *pNext;
	DrawGraphInfo *pDrawInfo;
	int iCount;
} YuvDataInfo;

typedef void (*DRAW_YUV_CallBack)(long _lPlayerHandle, YuvDataInfo* _ptYuv, int _iSize, void* _pvUdata);
typedef struct tagDrawYuvNotify
{
	int iSize;
	DRAW_YUV_CallBack pYuvCallBack;
	void* pvUdata;
	int iType;		//0YV12,1NV12
} DrawYuvNotify;

typedef struct tagCudaInfo
{
	int iSize;
	int iGpuId;
	void* pvCudaCtx;
} CudaInfo;

#define LANGUAGE_ENG							0
#define LANGUAGE_CHN							1

typedef struct tagDrawEnable
{
	int		iSize;			//Structure size
	int		iType;			//Playback library drawing line type parameter: DRAW_ TYPE_ FACE_ TARGET~DRAW_ TYPE_ MAX
	int		iEnable;		//Playback library line drawing enable parameters: 1. Enable line drawing, 2. Turn off line drawing
	int		iMaxTrackTime;	//For trace drawing only
	float	fAlpha;			//for false color images
	int		iLanguage;		
}DrawEnable;

typedef DrawEnable DrawFaceInfo;

typedef struct tagPictureData
{
	int			iDataLen;		//Image length
	char*		pcPicData;		//Picture raw data, the upper can be directly saved as a picture,no need to free
} PictureData, *pPictureData;

//main message callback
typedef void (*PLAYER_MAIN_NOTIFY)(unsigned int _uiID, unsigned int _uiType, void* _pvData, int _iSize, void* _pvUser);
typedef struct tagPlayerMainNotify
{
	int iSize;
	PLAYER_MAIN_NOTIFY  pPlayerMainFun;
	void* pvUdata;
}PlayerMainNotify;

#define DIGITAL_WATERMARK_CORRECT		0    //Checked correctly
#define DIGITAL_WATERMARK_NOTCORRECT    1    //Checked failed
typedef struct tagPlayerDigitalWaterMark
{
	int  iType;                        //Whether tampered
	int  iCharSet;                     //0 UTF-8   1: GB2312
	char cDigitalWaterMark[LEN_256];   //watermark content
	unsigned long long	ullCurrentTime;		//Current time, local time
	char				cMac[LEN_128];		//Device MAC Content
	char				cDevModel[LEN_256]; //Equipment model content
}PlayerDigitalWaterMark;


/**********************************************************************************************
* Main Notify Type                                                                      
**********************************************************************************************/
#define PLAYER_MAIN_NOTIFY_DIGITAL_WATERMARK   0  //digital water mark


/**********************************************************************************************
* Draw Type                                                                      
**********************************************************************************************/
#define DRAW_TYPE_FACE_TARGET		0
#define DRAW_TYPE_FACE_ATTR			1
#define DRAW_TYPE_VCA_RULE			2
#define DRAW_TYPE_VCA_TARGET		3
#define DRAW_TYPE_VCA_ATTR			4
#define DRAW_TYPE_ILLEGAL_PARK		5
#define DRAW_TYPE_TEMP_DETEC        6
#define DRAW_TYPE_LIGHTNING         7
#define DRAW_TYPE_TARGET_CB         8
#define DRAW_TYPE_VCATRACK			9
#define DRAW_TYPE_PCOLOR			10
#define DRAW_TYPE_POLICE			11
#define DRAW_TYPE_VEST				12
#define DRAW_TYPE_TEMPERATURE		13
#define DRAW_TYPE_VCA_DEBUG_INFO    14
#define DRAW_TYPE_MAX				15

#define DRAW_FACE_TYPE_RECT			DRAW_TYPE_FACE_TARGET
#define DRAW_FACE_TYPE_TEXT			DRAW_TYPE_FACE_ATTR
/*********************************************************************************************/


/**********************************************************************************************
* Audio type                                                                      
**********************************************************************************************/
#define T_AUDIO8					0
#define T_YUV420					1
#define T_YUV422					2
/*********************************************************************************************/


/**********************************************************************************************
* Play Mode                                                                      
**********************************************************************************************/
#define	PLAYMODE_FILE				0		//File Mode Play
#define	PLAYMODE_VOD_FILE			1		//VOD Mode Play
#define	PLAYMODE_STREAM				2		//Stream Mode Play
#define PLAYMODE_UNIVERSAL_FILE     3       // universal file mode play
/*********************************************************************************************/


/**********************************************************************************************
* Sleep Time                                                                     
**********************************************************************************************/
#define	SLEEP_1						1		//1 Millisecond
#define	SLEEP_100					100		//100 Millisecond
/*********************************************************************************************/


/**********************************************************************************************
* Return value error code meaning                                                                        
**********************************************************************************************/
#define RET_INVALID_PLAYERID		-1		//Illegal PLAYER ID
#define RET_ERR_PLAYMODE			-2		//Play Mode Err
#define RET_INVALID_PARAM			-3		//Illegal Parameter
/*********************************************************************************************/


/**********************************************************************************************
* Refresh function control code                                                                        
**********************************************************************************************/
#define CTRL_REFRESHPLAYER			0		//Initialize The PLAYER Window As A Black Background

#define PLAY_SPEED_VALUE_1			1		//2-Fold Velocity Value
#define PLAY_SPEED_VALUE_2			2		//4-Fold Velocity Value
#define PLAY_SPEED_VALUE_3			3		//8-Fold Velocity Value
#define PLAY_SPEED_VALUE_4			4		//16-Fold Velocity Value
#define PLAY_SPEED_VALUE_5			5		//32-Fold Velocity Value

#define PLAY_SPEED_2X_RATE			2		//2-fold rate
#define PLAY_SPEED_4X_RATE			4		//4-fold rate
#define PLAY_SPEED_8X_RATE			8		//8-fold rate
#define PLAY_SPEED_16X_RATE			16		//16-fold rate
#define PLAY_SPEED_32X_RATE			32		//32-fold rate
/*********************************************************************************************/


/**********************************************************************************************
* Mode Rule                                                                    
**********************************************************************************************/
#define MODERULE_AUTO_ADJUST_DRAW_NO				(0x00)	//Adaptive Data with Different Resolution--No
#define MODERULE_AUTO_ADJUST_DRAW_YES				(0x01)	//Adaptive Data with Different Resolution--Yes
#define MODERULE_AUTO_ADJUST_STREAM_PLAY_SPEED_YES	(0x11)	//Adaptively adjust the playback rate of streaming mode -- yes
#define MODERULE_AUTO_ADJUST_STREAM_PLAY_SPEED_NO	(0x10)	//Adaptively adjust the playback rate of streaming mode -- No
#define MODERULE_STREAM_ADAPTIVE					(0x24)	//Set to adaptive mode
#define MODERULE_STREAM_PLAY_BALANCE				(0x23)	//Set to Equilibrium Mode
#define MODERULE_STREAM_PLAY_NO_DELAY				(0x22)	//Set to no-delay mode
#define MODERULE_STREAM_PLAY_HIGH_SMOOTH			(0x21)	//Set to High Fluency Mode
#define MODERULE_STREAM_PLAY_LOW_DELAY				(0x20)	//Set to Low Delay Mode
#define MODERULE_AVIDEO								(0x30)	//Set to Audio and Video
#define MODERULE_PURE_AUDIO							(0x31)	//Set to pure audio mode
#define MODERULE_FAST_FORWARD_SKIP_I				(0x40)	//Set to Fast Forward Jump I Frame
#define MODERULE_FAST_FORWARD_NO_SKIP_I				(0x41)	//Set to Fast Forward No Jump I Frame
#define MODERULE_SINGLE_FILE						(0x50)	//Set to single file mode
#define MODERULE_MUTI_FILE							(0x51)	//Set to multi-file mode
#define MODERULE_FIX_RATIO							(0x60)	//Proportional video display
#define MODERULE_FIX_WINDOW							(0x61)	//Fill window display
#define MODERULE_VIDEO_OPTIMIZE_CLOSE				(0x70)	//Optimized closure of video effects
#define MODERULE_VIDEO_OPTIMIZE_OPEN				(0x71)	//Optimizing Opening of Video Effect
/*********************************************************************************************/


/*********************************************************************************************/
typedef void (CALLING_CONVENTION* pfCBPlayEnd)(int _iID);
#ifdef __WIN__
typedef void (CALLING_CONVENTION* pfCBGetDecAV)(int _iID, const DecAVInfo* _pDecAVInfo, void* _iUser);
#endif
typedef void (CALLING_CONVENTION* pfCBVideoEdit)(int _iNotifyCode);
#ifndef pfCBDrawFun
typedef int  (CALLING_CONVENTION* pfCBDrawFun)(long _lHandle, PLAYHDC _hDc, void* _lUserData);
#endif
typedef int  (CALLING_CONVENTION* pfCBDrawFunEx)(long _lHandle, PLAYHDC _hDc, long _lWidth, long _lHeight, void* _lUserData);
#ifdef __WIN__
typedef int  (CALLING_CONVENTION* pfCBCommonEventNotify)(int _iPlayerID, int _iEventMessage);
#else
typedef int (*pfCBCommonEventNotify)(int _iPlayerID, int _iEventMessage, void* _pUserData);
#endif
typedef int  (CALLING_CONVENTION* pfCBCommonEventNotifyEx)(int _iPlayerID, int _iEventMessage, void* _lpUserData);
typedef void (__stdcall* pfAudioCaptureCbk)(unsigned char* _pucData, int _iLen, void* _pvUserData);
//Callback function of original stream
typedef void (__stdcall* pfRawFrameCbk)(int _iPlayerID, unsigned char* _pucData, int _iLen, void* _pvUserData);
typedef void (*pfCBGetRaw)(int _iID, char* _pData, int _iSize, void* _iUser);
//Audio acquisition for intercom
typedef int (*RECORD_VOICE_NOTIFY)(unsigned char *_pucAuidoBuffer, int _iAudioLen);

//Create player type flags on demand
typedef enum __tagPlayModeCmd
{
	E_NORMAL_PLAYER				= -1,
	E_FILE_ONLYDECODE			= 0,			//File mode decoding only
	E_STREAM_ONLYDECODE			= 1,			//Stream mode decoding only
	E_YUV_PLAYER				= 2,			//YUV Player
	E_RGB_PLAYER				= 3,			//RGB Player
	E_SYC_PLAYER				= 4,			//Sync Player
	E_VOD_RAWNOTIFY				= 5,			//Front-end playback original stream callback
	E_HWDECODE_PLAYER			= 6,			//Hard Dec
	E_CUDA_STREAMPLAYER			= 7,            //CUDA
	E_NORMAL_FILEPLAYER			= 8,            //File Mode Player
	E_NORMAL_STREAMPLAYER		= 9,            //Stream Mode Player
	E_NORMAL_VODPLAYER			= 10,           //VOD Mode Player
	E_CUDA_FILE_ONLYDECODE		= 11,           //CUDA File mode decoding only
	E_CUDA_FILEPLAYER			= 12,			//CUDA File Mode Player
	E_UNIVERSAL_STREAMPLAYER	= 13,			//universal flow Player
	E_CUDA_STREAM_ONLYDECODE	= 14,            //CUDA Stream mode decoding only
	E_UNIVERSAL_FILEPLAYER      = 15,
	E_HW_VOD_PLAYER				= 16,
	E_HWDECODE_D3D11_PLAYER     = 17
}PlayModeCmd, *LPPlayModeCmd, linux_PlayModeCmd;

#define SINGLE_THREAD_WORK		0	//Single Thread Decoding Mode
#define MULTI_THREAD_WORK		1	//Multithread Decoding Mode
#define DEFAULT_THREAD_COUNT	4	//The default number of worker threads in multithreaded decoding mode is 4

#define STREAM_DECODE_MODE		0
#define FRAME_DECODE_MODE		1

typedef struct tagDecoderPara		//SDK defaults to multithreaded decoding mode
{
	int iSize;
	int iWorkMode;		//Decoder working mode: 0-->Single Thread: 1-->Multithread  
	int iThreadCount;	//Number of worker threads in multithreading mode, default is 4
	int iDecodeMode;	//Decoding mode: 0--stream decoding, 1--frame decoding
} DecoderPara, linux_DecoderPara;

#define MAX_FILENAME_LEN	256
typedef struct tagFilePlayer
{
	int				iSize;
	PLAYHWND		hWnd;
	char			cFileName[MAX_FILENAME_LEN];
	DecoderPara		tDecoderPara;
	int				iWndFlag;			//Property identifying wnd object: 0 -- QtWidget object (default), 1 -- QtLayout object
	void*			ptFileOperate;		//file opretor function
	int             iFileOperateBufLen;
} FilePlayer, *pFilePlayer, linux_FilePlayer, *plinux_FilePlayer, UniversalFilePlayer, *PUniversalFilePlayer;

typedef struct tagStreamPlayer
{
	int				iSize;
	PLAYHWND		hWnd;
	unsigned char	ucVideoHeadBuf[PLAY_VIDEO_HEADER_LEN];
	int				iMaxStreamBufSize;
	DecoderPara		tDecoderPara;
	int				iWndFlag;			//Property identifying wnd object: 0 -- QtWidget object (default), 1 -- QtLayout object
} StreamPlayer, *pStreamPlayer, VodPlayer, *pVodPlayer, linux_StreamPlayer, *plinux_StreamPlayer, linux_VodPlayer, *plinux_VodPlayer;

typedef struct tagCudaPlayer
{
	int				iSize;
	int				iGpuID;
	PLAYHWND		hWnd;
	unsigned char	ucVideoHeadBuf[PLAY_VIDEO_HEADER_LEN];
}CudaPlayer, pCudaPlayer;

typedef struct tagCudaFilePlayer
{
	int				iSize;
	int				iGpuID;
	PLAYHWND		hWnd;	//Window handle passes NULL, decoding only and not displaying
	char			cFileName[MAX_FILENAME_LEN];
} CudaFilePlayer, *pCudaFilePlayer;

typedef struct tagUniversalStreamPlayer
{
	int				iSize;
	PLAYHWND		hWnd;
	DecoderPara		tDecoderPara;
} UniversalStreamPlayer, *pUniversalStreamPlayer;

typedef struct __tagPlayerHeader
{
	int			iSize;
	PLAYHWND	hWnd;
	int			iWidth;
	int			iHeight;
	int			iWndFlag;			//Property identifying wnd object: 0 -- QtWidget object (default), 1 -- QtLayout object
} TPlayerHeader, *PTPlayerHeader;

typedef void (CALLING_CONVENTION* FISHEYE_CallBack)(int _iID, int _iSubID, PLAYHDC _pvDC, unsigned int _uiWidth, unsigned int _uiHeight, void* _pvUsrData);

//Installation Method of Fisheye Camera
#define FEC_MOUNTING_WALL			1	//Wall mounting method (normal level)
#define FEC_MOUNTING_FLOOR			2	//Ground Installation (Normal Up)
#define FEC_MOUNTING_CEILING		3	//Top mounting mode (normal downward)

//Correction Method of Fisheye Camera
#define FEC_CORRECT_PTZ		0x100		//PTZ 
#define FEC_CORRECT_180		0x200		//180 degree correction
#define FEC_CORRECT_360		0x300		//360 Panoramic Correction
#define FEC_CORRECT_LAT		0x400		//Latitude development
#define FEC_CORRECT_FE      0x500		//fish eye

//Setting Fisheye Correction Parameter CMD
#define CMD_CORRECT_PTZPARA				1		//PTZ Correction parameter
#define CMD_CORRECT_CYCLERADIUS			2		//Fisheye image center parameter for the center, this command only supports acquisition
#define CMD_CORRECT_WIDESCANOFFSET		3		//180 or 360 degree correction parameters
#define CMD_CORRECT_DISPlAY_PARA		4		//fish player diaplay para
#define CMD_CORRECT_SELECTEDWINDOW_PARA		5		//fish player Selected window para
#define CMD_RESERVE_LAST_FRAME			0XFF	//Whether to keep the last frame or not,0-No reservation,1-reservation. Default does not reserve, video screen display black screen.

//fish player diaplay method
#define FISHPLAYER_DISPLAY_FISH        			1		//Fisheye
#define FISHPLAYER_DISPLAY_180         			2		//180 panorama  
#define FISHPLAYER_DISPLAY_360         			3		//360 panorama
#define FISHPLAYER_DISPLAY_360_1PTZ    			4		//360 panorama +ptz
#define FISHPLAYER_DISPLAY_360_3PTZ    			5		//360 panorama+3ptz
#define FISHPLAYER_DISPLAY_360_6PTZ    			6		//360 panorama+6ptz
#define FISHPLAYER_DISPLAY_360_8PTZ    			7		//360 panorama+8ptz
#define FISHPLAYER_DISPLAY_2PTZ        			8		//2ptz
#define FISHPLAYER_DISPLAY_4PTZ        			9		//4ptz
#define FISHPLAYER_DISPLAY_FISH_3PTZ   			10		//Fisheye +3ptz
#define FISHPLAYER_DISPLAY_FISH_8PTZ   			11		//Fisheye +8ptz
#define FISHPLAYER_DISPLAY_LAT         			12		//Panorama-latitude unfolding
#define FISHPLAYER_DISPLAY_LAT_3PTZ    			13		//panorama +3ptz
#define FISHPLAYER_DISPLAY_LAT_8PTZ    			14		//panorama +8ptz
#define FISHPLAYER_DISPLAY_SOURCE      			15		//Original
#define FISHPLAYER_DISPLAY_FISH_4PTZ   			16		//Fisheye +4ptz
#define FISHPLAYER_DISPLAY_LAT_4PTZ   			17		//panorama +4ptz
#define FISHPLAYER_DISPLAY_MAX	   				18		//Maximum numeric value for the display type

//PTZ Return to the contour point of the corresponding image type
#define PTZ_RET_TYPE_NONE	 0x0000		//Instead of returning contour points, only images are returned
#define PTZ_RET_TYPE_FISH	 0x1000		//PTZ Return to the outline of the fish eye image
#define PTZ_RET_TYPE_180	 0x2000		//PTZ Return to 180 degree correction image contour points, temporarily not supported
#define PTZ_RET_TYPE_360	 0x3000		//PTZ Return to the outline point of 360 degree corrected image
#define PTZ_RET_TYPE_LAT	 0x4000		//PTZ Return to the contour point of the latitude unwrapped corrected image
typedef struct tagCorrectPtzPara
{
	int				iSize;
	int				iPtzID;				//Ptz window number, range 0-7
	int				iPTZPositionX;		//PTZ Displayed central position X coordinates
	int				iPTZPositionY;		//PTZ Display center position Y coordinates
	int				iZoom;				//PTZ Displayed range parameters
	int				iPTZRstWidth;		//PTZ The width of the returned image
	int				iPTZRstHeight;		//PTZ Return the height of the image
	int				iPTZRetType;		//PTZ Return to the corresponding image type
} CorrectPtzPara, *pCorrectPtzPara;

typedef struct tagCorrectCyclePara
{
	int		iSize;					
	int		iRadiusLeft;		//The leftmost X-coordinate of a circle, expressed in tens of thousands of decimal ratios
	int		iRadiusRight;		//The rightmost X-coordinate of a circle, expressed in tens of thousands of decimal ratios
	int		iRadiusTop;			//Y coordinates on the top edge of a circle, expressed in tens of thousands of decimal ratios
	int		iRadiusBottom;		//Y coordinates at the bottom of a circle, expressed in decimal ratio
} CorrectCyclePara, *pCorrectCyclePara;

typedef struct tagCorrectWideScanPara
{
	int		iSize;					
	float   fWideScanOffset;        // Migration angles corrected at 180 or 360 degrees
} CorrectWideScanPara, *pCorrectWideScanPara;

typedef struct tagCorrectDisplayPara
{				
	int					iDisplayMethod;	//display method: 4--360 panorama +ptz
} CorrectDisplayPara, *pCorrectDisplayPara;

typedef struct tagCreateCorrectPara
{
	int					iSize;					
	int					iPlaceType;		//Installation Method of Fisheye Camera
	int					iCorrectType;	//Correction Method of Fisheye Camera
	CorrectCyclePara	tCycleRadius;	//Fisheye image center parameters
	CorrectWideScanPara	tWideScanPara;	//80 or 360 Degree Corrected Migration Angle
	CorrectPtzPara		tPtzPara;		//PTZ Correction parameter
	PLAYHWND			hWnd;
	CorrectDisplayPara	tDisplayPara;	//display para
} CreateCorrectPara, *pCreateCorrectPara;

//Snapshot type
#define CAPTURE_PICTURE_TYPE_BMP		1
#define CAPTURE_PICTURE_TYPE_JPG		2 
#define CAPTURE_PICTURE_TYPE_FEC_BMP	3
#define CAPTURE_PICTURE_TYPE_FEC_JPG	4 
#define CAPTURE_PICTURE_TYPE_IFRAME_YUV	5 
#define CAPTURE_PICTURE_TYPE_FAST_JPG	6


#define DEFAULT_CYCLE_RADIUS_LEFT		0
#define DEFAULT_CYCLE_RADIUS_RIGHT		10000
#define DEFAULT_CYCLE_RADIUS_TOP		0
#define DEFAULT_CYCLE_RADIUS_BOTTOM		10000

#define MAX_FEC_TRACK_COUNT		8
#define START_ALL_FEC_TRACK		-1
#define STOP_ALL_FEC_TRACK		-1
typedef struct tagFECTrackInfo
{
	int			iSize;
	int			iWindowCount;						//Number of windows to be tracked, currently up to 8PTZ tracing is supported
	int			iPtzSubID[MAX_FEC_TRACK_COUNT];		//Each PTZ tracks the corresponding correction ID, and the SubID returned by interface TC_CreateFishEyeCorrect during PTZ correction
} FECTrackInfo, *pFECTrackInfo;

typedef struct tagSelectedWindowPara
{				
	int			iWinIdx;		//Window index number, starting from 0
	int			iDrawColor;		//Draw the selection box color
} SelectedWindowPara, *pSelectedWindowPara;

typedef struct _SwscaleInfo
{
	char* yuv;
	int width;
	int height;
} SwscaleInfo;

//Play direction
#define DIR_FORWARD						0				//Positive direction
#define DIR_REVERSE						1				//opposite direction

typedef struct tagSeekByTenThousandPercent
{
	int iSize;
	int iTenThousandPercent;                            //Ten thousandth ratio
} SeekByTenThousandPercent, *pSeekByTenThousandPercent;

#define TENTHOUSANDTH_RATIO_COORDINATE		0		//Ten thousandth ratio coordinates
#define VIDEO_RESOLUTION_COORDINATE			1		//Video resolution coordinates

#ifndef VIDEO_CONVOER_AREA
#define VIDEO_CONVOER_AREA			8	//Number of video occlusion areas
#endif
typedef struct tagVideoCoverPara
{
	int			iEnable;
	int			iCoordinateType;
	int			iAreaCount;
	RECT		tAreaRect[VIDEO_CONVOER_AREA];
} VideoCoverPara, *pVideoCoverPara;

typedef struct tagComposePlayerPara
{
	int		iPlayerId;		//Composite screen PlayerId, initial value must be -1, as 0 is a valid value,TC_CreatePlayer/TC_CreatePlayerFromFile/TC_CreatePlayerFromStreamInterface return
	int		iRegionNumber;	//PlayerThe display area number on the composite screen is 0, 1, 2, 3, etc., in order of rows and columns from left to right and from top to bottom, from large to small. Do not specify the area and pass in -1
	int     iScaleW;
	int     iScaleH;
} ComposePlayerPara, *pComposePlayerPara;

typedef struct tagCpsWinPara
{
	int		iPlayerId;			//The PlayerId of the video played in the child window must have an initial value of -1, as 0 is a valid value returned by the TC_Create Player... series interface
	int		iRegionNumber;		//Reserved parameters, do not assign values
	int     iScaleW;			//The width of the scaled video is not specified and is calculated internally by the SDK
	int     iScaleH;			//The height of the scaled video is calculated internally by ssdk without specifying the transmission of 0
	RECT	rcArea;				//Player displays rectangles in sub regions on the composite screen
} CpsWinPara, *pCpsWinPara;
#define DEFAULT_COMPOSE_FRMRATE			30				//The default frame rate for composite images is 30
#define MAX_COMPOSE_ROWS				25				//Supports up to 25 lines of image synthesis
#define MAX_COMPOSE_COLUMNS				25				//Supports up to 25 columns of image synthesis
#define MAX_COMPOSE_PLAYER_COUNT		MAX_COMPOSE_ROWS * MAX_COMPOSE_COLUMNS			//Supports up to 625 image synthesis
typedef void (*ComposeDataCallBack)(int _iID, YuvDataInfo* _ptYuv, int _iCount, int _iSize, void* _pvUdata);

//Dynamic get Compose Param struct
typedef struct tagComposeDynaPara
{
	int					iCpsFrt;						//The frame rate of the synthesized image is not specified as 0 in the upper layer, and it is processed internally according to the default 30 frames in the library
	int					iCpsW;							//The synthesized image has a wide resolution, and the upper layer does not specify the transmission of 0. The library processes it internally according to the default 1920
	int					iCpsH;							//The synthesized image has a high resolution, and the upper layer does not specify the transmission of 0. The library processes it internally at default 1080
	PLAYHWND			hWnd;							//Composite image display window object handle
	RECT				rcDisplayArea;					//Composite image display window area rectangle
	Tvca_RGB			tBgClr;							//Composite image background color
	//Subwindow Player Param
	int					iSubWinCount;					//The number of sub windows in the composite image should not exceed MAX-COMPOSE.PLAYERCOUNT
	int					iSizeOfSubWin;					//The size of the player parameter structure is sizeof (CpsWinPara)
	CpsWinPara*			ptSubWinList;					//Player array, iPlayerId passing -1 indicates that the current sub window does not need to play the video, and the SDK refreshes internally to the background color
} ComposeDynaPara, *pComposeDynaPara;

//Dynamically retrieve composite parameter callback function, return 0: parameter retrieval successful, return -1: parameter retrieval failed
typedef int (*CBFun_GetCpsPara)(int _iCpsId, ComposeDynaPara* _ptDyncPara, int _iParaSize, void* _pvUdata);

typedef struct tagCreateComposeRenderer
{
	//Composite screen layout parameters
	int				iRows;								//
	int				iColumns;							//
	//Composite screen video parameters
	int				iFrmRate;							//Synthetic image frame rate, upper layer does not specify transmission of 0, calculated internally in the library
	int				iWidth;								//The synthesized image has a wide resolution, and the upper layer does not specify the transmission of 0. It is calculated internally in the library
	int				iHeight;							//The synthesized image has high resolution, and the upper layer does not specify the transmission of 0. The internal calculation of the library
	PLAYHWND		hWnd;								//Composite image display window object handle
	int				iWndFlag;							//Reserved fields
	int				iReserve;							//Reserved fields
	//Composite screen player (channel) parameters
	int				iPlayerCount;						//The number of players that need to be synthesized
	int				iSizeofPlayerPara;					//sizeof(ComposePlayerPara)
	ComposePlayerPara	tComposePlayerArr[MAX_COMPOSE_PLAYER_COUNT];	//Player array
	Tvca_RGB		tBgClr;								//Composite screen background color
	int				iPicCnt;							//Number of composite images. This parameter can be calculated from iRows * iColumns without assigning a value to the uniform distribution; This parameter for irregular layout must be assigned a value
	int				iPicLayout;							//When iPicCnt is 2, 0- represents a 1 * 2 layout; 1- represents a 2 * 1 layout
	//When iPicCnt is 10, 0- represents a 1+9 layout; 1- represents a 2+8 layout
	ComposeDataCallBack	pCallBackData;						//Composite image data callback, mutually exclusive with internal rendering, registering callback will not display composite image
	void*				pvUsrData;							//Register callback function with user data attached
	CBFun_GetCpsPara	pfCpsParaFun;						//Register a callback with SDK to dynamically obtain synthesis parameters
	void*				pvDynaParaUData;					//Dynamically obtain synthetic parameters with user data attached
} CreateComposeRenderer, *pCreateComposeRenderer;

#define RETAIN_LAST_FRMIMAGE		0
#define DRAW_BLACK_BACKGROUND		1 
typedef struct tagDestroyRendererPara
{
	int				iRetainLastFrmImage;	//Whether to keep the last frame of the image: 0- Keep the last image, 1- Do not keep it	
} DestroyRendererPara, *pDestroyRendererPara;

typedef struct tagComposeRemovePlayer
{
	int				iPlayerId;				//Composite Screen PlayerId
	int				iRetainLastFrmImage;	//Keep last image: 0- Keep last image, 1- Do not keep	
} ComposeRemovePlayer, *pComposeRemovePlayer;

typedef struct tagComposePlayerYuv
{
	int				iRegionNumber;	//The display area number of the Player on the composite screen, in order of row and column from left to right and top to bottom, is 0, 1, 2, 3... No specified area is passed in -1
	int				iWidth;
	int				iHeight;
	unsigned char   *pBuf;
	int				iBufLen;
	int             iYuvType;//0:IYUV(I420)  1:IYV12
} ComposePlayerYuv, *pComposePlayerYuv;

//TC_SetComposeRendererParaΩ”ø⁄√¸¡ÓID
#define CMD_RENDERER_PARA_ADD_PLAYER			0		//Add 1 player to the composite renderer, corresponding to the structure ComposePlayerPara
#define CMD_RENDERER_PARA_REMOVE_ONE_PLAYER		1		//Remove one player from the composition renderer, corresponding to the structure ComposeRemovePlayer
#define CMD_RENDERER_PARA_REMOVE_ALL_PLAYER		2		//Delete all players bound to the synthesizer without parameters
#define CMD_RENDERER_PARA_ADD_YUV				3		//Add YUV data
#define CMD_RENDERER_PARA_SET_SCALE				4		//Set the converted YUV width and height

#define CMD_COMPOSE_TYPE_NORMAL					0		//Normal mode
#define CMD_COMPOSE_TYPE_SCALE					1		//Callback each scaled YUV data
#define CMD_COMPOSE_TYPE_DYNA					2		//A synthesizer that supports arbitrary dragging and dynamically updating parameters for alien layouts

typedef struct tagPcmVoiceCapture
{
	int					iVoiceCaptureId;		//Capture ID NVD_AUDIO_CPTURE, ONVIF_AUDIO_CPTURE supports up to 8
	RECORD_VOICE_NOTIFY	pVoiceCbk;				//Pointer to the RECORD_VOICENOTIFY type of sound capture callback function
} PcmVoiceCapture, *pPcmVoiceCapture;

//CTRL_REG_DEC_BLOCK_CALLBACK
typedef struct tagDecBlockNotify{
	pfCBGetDecAV pNotifyFun;
	void* pvUdata;
}DecBlockNotify;

//CTRL_BLOCK_GETBUFFER
typedef  struct tagGetBlokBuffer{

	void*			pBlock;	//Pass in parameters, retrieve the decoded data pointer of the video obtained from the callback function, and register the CTRL_REG-DEC_SLOCK_CALLBACK using this command
	unsigned char*	pBuf;	//Send out parameters and return yuv data pointer
	int             iBufLen;//Output parameters, return yuv data length
}GetBlockBuffer;

//CTRL_GET_BEGINEND_TIME
typedef  struct tagGetTimeStamp{

	unsigned int			uiFirstTimeStamp;		//First frame timestamp
	unsigned int			uiLastTimeStamp;		//Last frame timestamp
	unsigned int			uiFirstAbsTime;			//The first absolute time
	unsigned int			uiLastAbsTime;			//Last absolute time
}GetTimeStamp;

typedef struct tagGetPlayerIDByHwnd
{
	PLAYHWND			hWnd;		
	int					iPlayerID;
} GetPlayerIDByHwnd, *pGetPlayerIDByHwnd;

#endif

