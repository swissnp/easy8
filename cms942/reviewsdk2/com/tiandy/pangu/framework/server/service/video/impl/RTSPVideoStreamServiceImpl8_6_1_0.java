/*
 * Decompiled with CFR 0.152.
 * 
 * Could not load the following classes:
 *  com.alibaba.fastjson.JSON
 *  com.alibaba.fastjson.JSONArray
 *  com.alibaba.fastjson.JSONObject
 *  com.tiandy.easy7.device.hostapi.vo.ChannelInfoVo
 *  com.tiandy.easy7.device.hostapi.vo.DeviceCommonQueryVo
 *  com.tiandy.easy7.device.hostapi.vo.DeviceDetailVo
 *  com.tiandy.easy7.device.hostapi.vo.MiddlewareInfoVo
 *  com.tiandy.easy7.device.hostapi.vo.VideoHostInfoVo
 *  com.tiandy.easy7.rec.recplanapi.service.IRecCenterStorageController
 *  com.tiandy.easy7.rec.recplanapi.vo.RecCameraVo
 *  com.tiandy.easy7.rec.recplanapi.vo.RecConfigQueryNewVo
 *  com.tiandy.pangu.framework.deviceapi.service.IDeviceManagerController
 *  com.tiandy.pangu.framework.deviceapi.vo.DeviceQueryVo
 *  com.tiandy.pangu.framework.feignutil.util.FeignService
 *  com.tiandy.pangu.framework.log.util.TdClassLog
 *  com.tiandy.pangu.framework.sdk.api.remote.IDeviceInfoSupplyExtRemote
 *  com.tiandy.pangu.framework.sdk.api.vo.GetRtspReqVo
 *  com.tiandy.pangu.framework.sdk.api.vo.GetRtspRespVo
 *  com.tiandy.pangu.framework.server.common.ValidationEnum
 *  com.tiandy.pangu.framework.server.service.validation.ValidationService
 *  com.tiandy.pangu.framework.server.service.video.RTSPVideoStreamService
 *  com.tiandy.pangu.framework.server.util.PropertiesUtils
 *  com.tiandy.pangu.framework.server.util.TimeToolsVo
 *  com.tiandy.pangu.framework.statuscode.enums.StatusCodeEnum
 *  com.tiandy.pangu.framework.statuscode.vo.RestApiResultVo
 *  org.apache.commons.lang3.StringUtils
 *  org.slf4j.Logger
 *  org.slf4j.LoggerFactory
 *  org.springframework.beans.factory.annotation.Autowired
 *  org.springframework.beans.factory.annotation.Qualifier
 *  org.springframework.context.annotation.Lazy
 *  org.springframework.stereotype.Service
 */
package com.tiandy.pangu.framework.server.service.video.impl;

import com.alibaba.fastjson.JSON;
import com.alibaba.fastjson.JSONArray;
import com.alibaba.fastjson.JSONObject;
import com.tiandy.easy7.device.hostapi.vo.ChannelInfoVo;
import com.tiandy.easy7.device.hostapi.vo.DeviceCommonQueryVo;
import com.tiandy.easy7.device.hostapi.vo.DeviceDetailVo;
import com.tiandy.easy7.device.hostapi.vo.MiddlewareInfoVo;
import com.tiandy.easy7.device.hostapi.vo.VideoHostInfoVo;
import com.tiandy.easy7.rec.recplanapi.service.IRecCenterStorageController;
import com.tiandy.easy7.rec.recplanapi.vo.RecCameraVo;
import com.tiandy.easy7.rec.recplanapi.vo.RecConfigQueryNewVo;
import com.tiandy.pangu.framework.deviceapi.service.IDeviceManagerController;
import com.tiandy.pangu.framework.deviceapi.vo.DeviceQueryVo;
import com.tiandy.pangu.framework.feignutil.util.FeignService;
import com.tiandy.pangu.framework.log.util.TdClassLog;
import com.tiandy.pangu.framework.sdk.api.remote.IDeviceInfoSupplyExtRemote;
import com.tiandy.pangu.framework.sdk.api.vo.GetRtspReqVo;
import com.tiandy.pangu.framework.sdk.api.vo.GetRtspRespVo;
import com.tiandy.pangu.framework.server.common.ValidationEnum;
import com.tiandy.pangu.framework.server.service.validation.ValidationService;
import com.tiandy.pangu.framework.server.service.video.RTSPVideoStreamService;
import com.tiandy.pangu.framework.server.util.PropertiesUtils;
import com.tiandy.pangu.framework.server.util.TimeToolsVo;
import com.tiandy.pangu.framework.statuscode.enums.StatusCodeEnum;
import com.tiandy.pangu.framework.statuscode.vo.RestApiResultVo;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Date;
import java.util.List;
import org.apache.commons.lang3.StringUtils;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.beans.factory.annotation.Qualifier;
import org.springframework.context.annotation.Lazy;
import org.springframework.stereotype.Service;

@TdClassLog
@Service
public class RTSPVideoStreamServiceImpl8_6_1_0
implements RTSPVideoStreamService {
    private static final Logger log = LoggerFactory.getLogger(RTSPVideoStreamServiceImpl8_6_1_0.class);
    @Autowired
    @Lazy
    private IDeviceInfoSupplyExtRemote controller;
    @Autowired
    @Qualifier(value="transValidationImpl")
    private ValidationService validationService;

    public RestApiResultVo getRTSPBySid(GetRtspReqVo reqVo) {
        RestApiResultVo validation = this.validationService.validation((Object)reqVo, ValidationEnum.GETRTSP);
        if (null != validation) {
            return validation;
        }
        List<String> sId = this.filterDevice(reqVo.getSId());
        RestApiResultVo resultVo = new RestApiResultVo();
        try {
            DeviceCommonQueryVo vo = new DeviceCommonQueryVo();
            vo.setSIds(sId);
            ArrayList<GetRtspRespVo> respVoList = new ArrayList<GetRtspRespVo>();
            RestApiResultVo deviceRespVo = this.controller.getDeviceInfoByChListIds(vo);
            if (deviceRespVo.getContent() == null || ((List)deviceRespVo.getContent()).size() <= 0) {
                return RestApiResultVo.error((String)"API-VID-DEVICE-SIZE-NULL");
            }
            for (DeviceDetailVo detailVo : (List)deviceRespVo.getContent()) {
                GetRtspRespVo rtspRespVo = new GetRtspRespVo();
                ChannelInfoVo channelInfoVo = detailVo.getChannelInfo();
                if (channelInfoVo.getIDeviceType() != 5) continue;
                VideoHostInfoVo videoHostInfoVo = detailVo.getVideoHostInfo();
                MiddlewareInfoVo middlewareInfoVo = detailVo.getMiddlewareInfo();
                String nvrDeviceId = videoHostInfoVo.getSDeviceId();
                String midDeviceId = middlewareInfoVo.getSDeviceId();
                String midIp = middlewareInfoVo.getSIp();
                String midPort = middlewareInfoVo.getIPort().toString();
                Integer num = channelInfoVo.getNum();
                if (reqVo.getIp() == null || "".equals(reqVo.getIp().trim())) {
                    reqVo.setIp(midIp);
                }
                if (reqVo.getPort() == null || "".equals(reqVo.getPort().trim())) {
                    reqVo.setPort(PropertiesUtils.getValue((String)"rtsp.port"));
                }
                if (reqVo.getType() == null || "".equals(reqVo.getType().trim())) {
                    reqVo.setType("0");
                }
                StringBuffer strB = new StringBuffer();
                strB.append("rtsp://").append(reqVo.getIp()).append(":").append(reqVo.getPort()).append("/s?dev=").append(nvrDeviceId).append("&sup=").append(midDeviceId).append("&supip=").append(midIp).append("&support=").append(midPort).append("&ch=").append(num + 1).append("&type=").append(reqVo.getType());
                String url = strB.toString();
                rtspRespVo.setSId(detailVo.getSId());
                rtspRespVo.setUrl(url);
                respVoList.add(rtspRespVo);
            }
            resultVo.setSuccess();
            resultVo.setCount(respVoList.size());
            resultVo.setContent(respVoList);
        }
        catch (Exception e) {
            log.info(e.toString(), (Throwable)e);
            return RestApiResultVo.error((StatusCodeEnum)StatusCodeEnum.API_COMMON_ERR_ERROR, (Object)e.getMessage());
        }
        return resultVo;
    }

    public RestApiResultVo getRTSPBackBySid(GetRtspReqVo reqVo) {
        RestApiResultVo validation = this.validationService.validation((Object)reqVo, ValidationEnum.GETRTSPBACK);
        if (null != validation) {
            return validation;
        }
        List<String> sId = this.filterDevice(reqVo.getSId());
        RestApiResultVo resultVo = new RestApiResultVo();
        try {
            DeviceCommonQueryVo vo = new DeviceCommonQueryVo();
            vo.setSIds(sId);
            ArrayList<GetRtspRespVo> respVoList = new ArrayList<GetRtspRespVo>();
            RestApiResultVo deviceRespVo = this.controller.getDeviceInfoByChListIds(vo);
            if (deviceRespVo.getContent() == null || ((List)deviceRespVo.getContent()).size() <= 0) {
                return RestApiResultVo.error((String)"API-VID-DEVICE-SIZE-NULL");
            }
            for (DeviceDetailVo detailVo : (List)deviceRespVo.getContent()) {
                GetRtspRespVo rtspRespVo = new GetRtspRespVo();
                ChannelInfoVo channelInfoVo = detailVo.getChannelInfo();
                if (channelInfoVo.getIDeviceType() != 5) continue;
                VideoHostInfoVo videoHostInfoVo = detailVo.getVideoHostInfo();
                MiddlewareInfoVo middlewareInfoVo = detailVo.getMiddlewareInfo();
                String nvrDeviceId = videoHostInfoVo.getSDeviceId();
                String midDeviceId = middlewareInfoVo.getSDeviceId();
                String midIp = middlewareInfoVo.getSIp();
                Integer num = channelInfoVo.getNum();
                if (reqVo.getIp() == null || "".equals(reqVo.getIp().trim())) {
                    reqVo.setIp(midIp);
                }
                if (reqVo.getPort() == null || "".equals(reqVo.getPort().trim())) {
                    reqVo.setPort(PropertiesUtils.getValue((String)"rtsp.port"));
                }
                String startTime = TimeToolsVo.convertTimeFormat((String)reqVo.getStartTime());
                reqVo.setStartTime(startTime);
                if (StringUtils.isNotBlank((CharSequence)reqVo.getEndTime())) {
                    String endTime = TimeToolsVo.convertTimeFormat((String)reqVo.getEndTime());
                    reqVo.setEndTime(endTime);
                }
                if (reqVo.getStartTime().compareTo(reqVo.getEndTime()) >= 0) {
                    return RestApiResultVo.error((String)"API-VIDEOTEMPLATE-TIME-ERROR");
                }
                if (reqVo.getStorageType() == null || "".equals(reqVo.getStorageType().trim())) {
                    reqVo.setStorageType("1");
                }
                if (reqVo.getFileType() == null || "".equals(reqVo.getFileType().trim())) {
                    reqVo.setFileType("0");
                }
                StringBuffer strB = new StringBuffer();
                strB.append("rtsp://").append(reqVo.getIp()).append(":").append(reqVo.getPort()).append("/s?dev=").append(midDeviceId).append("&storageType=").append(reqVo.getStorageType()).append("&hostid=").append(nvrDeviceId).append("&starttime=").append(reqVo.getStartTime()).append("&endtime=").append(reqVo.getEndTime()).append("&filetype=").append(reqVo.getFileType()).append("&filename=").append(num);
                String url = strB.toString();
                rtspRespVo.setSId(detailVo.getSId());
                rtspRespVo.setUrl(url);
                respVoList.add(rtspRespVo);
            }
            resultVo.setSuccess();
            resultVo.setCount(respVoList.size());
            resultVo.setContent(respVoList);
        }
        catch (Exception e) {
            log.info(e.toString(), (Throwable)e);
            return RestApiResultVo.error((StatusCodeEnum)StatusCodeEnum.API_COMMON_ERR_ERROR, (Object)e.getMessage());
        }
        return resultVo;
    }

    public RestApiResultVo getRtspBackSaveById(GetRtspReqVo reqVo) {
        RestApiResultVo validation = this.validationService.validation((Object)reqVo, ValidationEnum.GETRTSPBACK);
        if (null != validation) {
            return validation;
        }
        List<String> sId = this.filterDevice(reqVo.getSId());
        RestApiResultVo resultVo = new RestApiResultVo();
        try {
            DeviceCommonQueryVo vo = new DeviceCommonQueryVo();
            vo.setSIds(sId);
            ArrayList<GetRtspRespVo> respVoList = new ArrayList<GetRtspRespVo>();
            RestApiResultVo deviceRespVo = this.controller.getDeviceInfoByChListIds(vo);
            if (deviceRespVo.getContent() == null || ((List)deviceRespVo.getContent()).size() <= 0) {
                return RestApiResultVo.error((String)"API-VID-DEVICE-SIZE-NULL");
            }
            for (DeviceDetailVo detailVo : (List)deviceRespVo.getContent()) {
                GetRtspRespVo rtspRespVo = new GetRtspRespVo();
                ChannelInfoVo channelInfoVo = detailVo.getChannelInfo();
                if (channelInfoVo.getIDeviceType() != 5) continue;
                VideoHostInfoVo videoHostInfoVo = detailVo.getVideoHostInfo();
                MiddlewareInfoVo middlewareInfoVo = detailVo.getMiddlewareInfo();
                String nvrDeviceId = videoHostInfoVo.getSDeviceId();
                String midDeviceId = middlewareInfoVo.getSDeviceId();
                String midIp = middlewareInfoVo.getSIp();
                String midPort = middlewareInfoVo.getIPort().toString();
                String storageId = "";
                Integer num = channelInfoVo.getNum();
                if (reqVo.getIp() == null || "".equals(reqVo.getIp().trim())) {
                    reqVo.setIp(midIp);
                }
                if (reqVo.getPort() == null || "".equals(reqVo.getPort().trim())) {
                    reqVo.setPort(PropertiesUtils.getValue((String)"rtsp.port"));
                }
                String startTime = TimeToolsVo.convertTimeFormat((String)reqVo.getStartTime());
                reqVo.setStartTime(startTime);
                if (StringUtils.isNotBlank((CharSequence)reqVo.getEndTime())) {
                    String endTime = TimeToolsVo.convertTimeFormat((String)reqVo.getEndTime());
                    reqVo.setEndTime(endTime);
                }
                if (reqVo.getStartTime().compareTo(reqVo.getEndTime()) >= 0) {
                    return RestApiResultVo.error((String)"API-VIDEOTEMPLATE-TIME-ERROR");
                }
                if (reqVo.getStorageType() == null || "".equals(reqVo.getStorageType().trim())) {
                    reqVo.setStorageType("0");
                }
                if (reqVo.getFileType() == null || "".equals(reqVo.getFileType().trim())) {
                    reqVo.setFileType("0");
                }
                IRecCenterStorageController service = (IRecCenterStorageController)FeignService.getService(IRecCenterStorageController.class);
                RecConfigQueryNewVo recConfigQueryNewVo = new RecConfigQueryNewVo();
                ArrayList<String> cameraIds = new ArrayList<String>();
                cameraIds.add(detailVo.getSId());
                recConfigQueryNewVo.setCameraIds(cameraIds);
                List recCameraVos = (List)service.listCurrentRecConfig(recConfigQueryNewVo).getContent();
                storageId = recCameraVos == null || recCameraVos.size() == 0 ? midDeviceId : ((RecCameraVo)recCameraVos.get(0)).getStorageServerDeviceId();
                StringBuffer strB = new StringBuffer();
                strB.append("rtsp://").append(reqVo.getIp()).append(":").append(reqVo.getPort()).append("/s?dev=").append(storageId).append("&storageType=").append(reqVo.getStorageType()).append("&hostid=").append(nvrDeviceId).append("&starttime=").append(reqVo.getStartTime()).append("&endtime=").append(reqVo.getEndTime()).append("&filetype=").append(reqVo.getFileType()).append("&filename=").append(num).append("&sup=").append(midDeviceId).append("&supip=").append(midIp).append("&support=").append(midPort);
                String url = strB.toString();
                rtspRespVo.setSId(detailVo.getSId());
                rtspRespVo.setUrl(url);
                respVoList.add(rtspRespVo);
            }
            resultVo.setSuccess();
            resultVo.setCount(respVoList.size());
            resultVo.setContent(respVoList);
        }
        catch (Exception e) {
            log.info(e.toString(), (Throwable)e);
            return RestApiResultVo.error((StatusCodeEnum)StatusCodeEnum.API_COMMON_ERR_ERROR, (Object)e.getMessage());
        }
        return resultVo;
    }

    public RestApiResultVo getRtspFromPCOfSMById(GetRtspReqVo reqVo) {
        RestApiResultVo validation = this.validationService.validation((Object)reqVo, ValidationEnum.GETRTSP);
        if (null != validation) {
            return validation;
        }
        RestApiResultVo resultVo = new RestApiResultVo();
        try {
            DeviceCommonQueryVo vo = new DeviceCommonQueryVo();
            vo.setSIds(reqVo.getSId());
            ArrayList<GetRtspRespVo> respVoList = new ArrayList<GetRtspRespVo>();
            RestApiResultVo deviceRespVo = this.controller.getDeviceInfoByChListIds(vo);
            if (deviceRespVo.getContent() == null || ((List)deviceRespVo.getContent()).size() <= 0) {
                return RestApiResultVo.error((String)"API-VID-DEVICE-SIZE-NULL");
            }
            for (DeviceDetailVo detailVo : (List)deviceRespVo.getContent()) {
                GetRtspRespVo rtspRespVo = new GetRtspRespVo();
                ChannelInfoVo channelInfoVo = detailVo.getChannelInfo();
                if (channelInfoVo.getIDeviceType() != 5) continue;
                VideoHostInfoVo videoHostInfoVo = detailVo.getVideoHostInfo();
                MiddlewareInfoVo middlewareInfoVo = detailVo.getMiddlewareInfo();
                String nvrDeviceId = videoHostInfoVo.getSDeviceId();
                String midDeviceId = middlewareInfoVo.getSDeviceId();
                String midIp = middlewareInfoVo.getSIp();
                String midPort = middlewareInfoVo.getIPort().toString();
                Integer num = channelInfoVo.getNum();
                if (reqVo.getType() == null || "".equals(reqVo.getType().trim())) {
                    reqVo.setType("0");
                }
                StringBuffer strB = new StringBuffer();
                IDeviceManagerController devManagerController = (IDeviceManagerController)FeignService.getService(IDeviceManagerController.class);
                DeviceQueryVo queryVo = new DeviceQueryVo();
                queryVo.setIDeviceType(Integer.valueOf(3));
                queryVo.setIProjectControl(Integer.valueOf(1));
                RestApiResultVo iProjectControl = devManagerController.queryDeviceInfo(queryVo);
                JSONArray pControlContent = JSONArray.parseArray((String)iProjectControl.getContent().toString());
                JSONObject pControlJson = pControlContent.getJSONObject(0);
                String pcSup = pControlJson.getString("sDeviceId");
                String pcIp = pControlJson.getString("sIp");
                if (reqVo.getIp() == null || "".equals(reqVo.getIp().trim())) {
                    reqVo.setIp(pcIp);
                }
                if (reqVo.getPort() == null || "".equals(reqVo.getPort().trim())) {
                    reqVo.setPort(PropertiesUtils.getValue((String)"rtsp.port"));
                }
                strB.append("rtsp://").append(reqVo.getIp()).append(":").append(reqVo.getPort()).append("/s?dev=").append(nvrDeviceId).append("&devsup=").append(midDeviceId).append("&sup=").append(pcSup).append("&supip=").append(midIp).append("&support=").append(midPort).append("&ch=").append(num + 1).append("&type=").append(reqVo.getType());
                String url = strB.toString();
                rtspRespVo.setSId(detailVo.getSId());
                rtspRespVo.setUrl(url);
                respVoList.add(rtspRespVo);
            }
            resultVo.setSuccess();
            resultVo.setCount(respVoList.size());
            resultVo.setContent(respVoList);
        }
        catch (Exception e) {
            log.info(e.toString(), (Throwable)e);
            return RestApiResultVo.error((StatusCodeEnum)StatusCodeEnum.API_COMMON_ERR_ERROR, (Object)e.getMessage());
        }
        return resultVo;
    }

    public RestApiResultVo getRtspBackFromPCOfSMById(GetRtspReqVo reqVo) {
        RestApiResultVo validation = this.validationService.validation((Object)reqVo, ValidationEnum.GETRTSPBACK);
        if (null != validation) {
            return validation;
        }
        RestApiResultVo resultVo = new RestApiResultVo();
        try {
            DeviceCommonQueryVo vo = new DeviceCommonQueryVo();
            vo.setSIds(reqVo.getSId());
            ArrayList<GetRtspRespVo> respVoList = new ArrayList<GetRtspRespVo>();
            RestApiResultVo deviceRespVo = this.controller.getDeviceInfoByChListIds(vo);
            if (deviceRespVo.getContent() == null || ((List)deviceRespVo.getContent()).size() <= 0) {
                return RestApiResultVo.error((String)"API-VID-DEVICE-SIZE-NULL");
            }
            for (DeviceDetailVo detailVo : (List)deviceRespVo.getContent()) {
                GetRtspRespVo rtspRespVo = new GetRtspRespVo();
                ChannelInfoVo channelInfoVo = detailVo.getChannelInfo();
                if (channelInfoVo.getIDeviceType() != 5) continue;
                VideoHostInfoVo videoHostInfoVo = detailVo.getVideoHostInfo();
                MiddlewareInfoVo middlewareInfoVo = detailVo.getMiddlewareInfo();
                String nvrDeviceId = videoHostInfoVo.getSDeviceId();
                String midDeviceId = middlewareInfoVo.getSDeviceId();
                String midIp = middlewareInfoVo.getSIp();
                String midPort = middlewareInfoVo.getIPort().toString();
                String storageId = "";
                Integer num = channelInfoVo.getNum();
                if (reqVo.getPort() == null || "".equals(reqVo.getPort().trim())) {
                    reqVo.setPort(PropertiesUtils.getValue((String)"rtsp.port"));
                }
                if (reqVo.getEndTime() == null || "".equals(reqVo.getEndTime().trim())) {
                    SimpleDateFormat sdf_date = new SimpleDateFormat("yyyy-MM-dd");
                    SimpleDateFormat sdf_time = new SimpleDateFormat("HH:mm:ss");
                    Date date = new Date();
                    reqVo.setEndTime(sdf_date.format(date) + "T" + sdf_time.format(date));
                }
                if (reqVo.getStorageType() == null || "".equals(reqVo.getStorageType().trim())) {
                    reqVo.setStorageType("1");
                }
                if (reqVo.getFileType() == null || "".equals(reqVo.getFileType().trim())) {
                    reqVo.setFileType("0");
                }
                IRecCenterStorageController service = (IRecCenterStorageController)FeignService.getService(IRecCenterStorageController.class);
                RecConfigQueryNewVo recConfigQueryNewVo = new RecConfigQueryNewVo();
                ArrayList<String> cameraIds = new ArrayList<String>();
                cameraIds.add(detailVo.getSId());
                recConfigQueryNewVo.setCameraIds(cameraIds);
                List recCameraVos = (List)service.listCurrentRecConfig(recConfigQueryNewVo).getContent();
                storageId = recCameraVos == null || recCameraVos.size() == 0 ? midDeviceId : ((RecCameraVo)recCameraVos.get(0)).getStorageServerDeviceId();
                IDeviceManagerController devManagerController = (IDeviceManagerController)FeignService.getService(IDeviceManagerController.class);
                DeviceQueryVo queryVo = new DeviceQueryVo();
                queryVo.setIDeviceType(Integer.valueOf(3));
                queryVo.setIProjectControl(Integer.valueOf(1));
                RestApiResultVo iProjectControl = devManagerController.queryDeviceInfo(queryVo);
                JSONArray pControlContent = JSONArray.parseArray((String)iProjectControl.getContent().toString());
                JSONObject pControlJson = pControlContent.getJSONObject(0);
                String pcSup = pControlJson.getString("sDeviceId");
                String pcIp = pControlJson.getString("sIp");
                if (reqVo.getIp() == null || "".equals(reqVo.getIp().trim())) {
                    reqVo.setIp(pcIp);
                }
                StringBuffer strB = new StringBuffer();
                strB.append("rtsp://").append(reqVo.getIp()).append(":").append(reqVo.getPort()).append("/s?dev=").append(storageId).append("&storageType=").append(reqVo.getStorageType()).append("&hostid=").append(nvrDeviceId).append("&starttime=").append(reqVo.getStartTime()).append("&endtime=").append(reqVo.getEndTime()).append("&filetype=").append(reqVo.getFileType()).append("&filename=").append(num).append("&sup=").append(pcSup).append("&supip=").append(midIp).append("&support=").append(midPort);
                String url = strB.toString();
                rtspRespVo.setSId(detailVo.getSId());
                rtspRespVo.setUrl(url);
                respVoList.add(rtspRespVo);
            }
            resultVo.setSuccess();
            resultVo.setCount(respVoList.size());
            resultVo.setContent(respVoList);
        }
        catch (Exception e) {
            log.info(e.toString(), (Throwable)e);
            return RestApiResultVo.error((StatusCodeEnum)StatusCodeEnum.API_COMMON_ERR_ERROR, (Object)e.getMessage());
        }
        return resultVo;
    }

    public List<String> filterDevice(List<String> sId) {
        ArrayList<String> sIdList = new ArrayList<String>();
        IDeviceManagerController deviceService = (IDeviceManagerController)FeignService.getService(IDeviceManagerController.class);
        if (null == deviceService) {
            return sIdList;
        }
        DeviceQueryVo deviceInfoVo = new DeviceQueryVo();
        deviceInfoVo.setIDeviceType(Integer.valueOf(5));
        deviceInfoVo.setSIds(sId);
        RestApiResultVo retDevice = deviceService.queryDeviceInfo(deviceInfoVo);
        if (retDevice.checkSuccess()) {
            JSONArray jsonArray = JSONArray.parseArray((String)retDevice.getContent().toString());
            for (Object obj : jsonArray) {
                JSONObject jsonObject = JSONObject.parseObject((String)JSON.toJSONString(obj));
                sIdList.add(jsonObject.getString("sId"));
            }
        }
        return sIdList;
    }
}
