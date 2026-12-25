/*
 * Decompiled with CFR 0.152.
 * 
 * Could not load the following classes:
 *  com.alibaba.fastjson.JSONArray
 *  com.alibaba.fastjson.JSONObject
 *  com.tiandy.pangu.framework.authapi.service.IAuthController
 *  com.tiandy.pangu.framework.authapi.service.ILoginProcessController
 *  com.tiandy.pangu.framework.authapi.service.IUserController
 *  com.tiandy.pangu.framework.authapi.vo.AttrCodeVo
 *  com.tiandy.pangu.framework.authapi.vo.HavePermissionVo
 *  com.tiandy.pangu.framework.authapi.vo.UserInfoVo
 *  com.tiandy.pangu.framework.authapi.vo.UserRoleExtendVo
 *  com.tiandy.pangu.framework.authapi.vo.UserRoleTypeVo
 *  com.tiandy.pangu.framework.feignutil.util.FeignService
 *  com.tiandy.pangu.framework.log.util.TdClassLog
 *  com.tiandy.pangu.framework.sdk.api.vo.AllUserRoleVo
 *  com.tiandy.pangu.framework.sdk.api.vo.AttrCodeReqVo
 *  com.tiandy.pangu.framework.sdk.api.vo.ResetPasswordDto
 *  com.tiandy.pangu.framework.sdk.api.vo.UserInfosVo
 *  com.tiandy.pangu.framework.server.common.DictionaryConstant
 *  com.tiandy.pangu.framework.server.common.ValidationEnum
 *  com.tiandy.pangu.framework.server.service.users.AuthUsersService
 *  com.tiandy.pangu.framework.server.service.validation.ValidationService
 *  com.tiandy.pangu.framework.server.service.version.AbstractVersionAdapter
 *  com.tiandy.pangu.framework.server.util.CheckEducation
 *  com.tiandy.pangu.framework.server.vo.UserInfo
 *  com.tiandy.pangu.framework.statuscode.vo.RestApiResultVo
 *  org.apache.commons.collections.CollectionUtils
 *  org.apache.commons.lang3.StringUtils
 *  org.springframework.beans.factory.annotation.Autowired
 *  org.springframework.beans.factory.annotation.Qualifier
 *  org.springframework.stereotype.Service
 */
package com.tiandy.pangu.framework.server.service.users.impl;

import com.alibaba.fastjson.JSONArray;
import com.alibaba.fastjson.JSONObject;
import com.tiandy.pangu.framework.authapi.service.IAuthController;
import com.tiandy.pangu.framework.authapi.service.ILoginProcessController;
import com.tiandy.pangu.framework.authapi.service.IUserController;
import com.tiandy.pangu.framework.authapi.vo.AttrCodeVo;
import com.tiandy.pangu.framework.authapi.vo.HavePermissionVo;
import com.tiandy.pangu.framework.authapi.vo.UserInfoVo;
import com.tiandy.pangu.framework.authapi.vo.UserRoleExtendVo;
import com.tiandy.pangu.framework.authapi.vo.UserRoleTypeVo;
import com.tiandy.pangu.framework.feignutil.util.FeignService;
import com.tiandy.pangu.framework.log.util.TdClassLog;
import com.tiandy.pangu.framework.sdk.api.vo.AllUserRoleVo;
import com.tiandy.pangu.framework.sdk.api.vo.AttrCodeReqVo;
import com.tiandy.pangu.framework.sdk.api.vo.ResetPasswordDto;
import com.tiandy.pangu.framework.sdk.api.vo.UserInfosVo;
import com.tiandy.pangu.framework.server.common.DictionaryConstant;
import com.tiandy.pangu.framework.server.common.ValidationEnum;
import com.tiandy.pangu.framework.server.service.users.AuthUsersService;
import com.tiandy.pangu.framework.server.service.validation.ValidationService;
import com.tiandy.pangu.framework.server.service.version.AbstractVersionAdapter;
import com.tiandy.pangu.framework.server.util.CheckEducation;
import com.tiandy.pangu.framework.server.vo.UserInfo;
import com.tiandy.pangu.framework.statuscode.vo.RestApiResultVo;
import java.util.ArrayList;
import java.util.Collection;
import java.util.List;
import org.apache.commons.collections.CollectionUtils;
import org.apache.commons.lang3.StringUtils;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.beans.factory.annotation.Qualifier;
import org.springframework.stereotype.Service;

@TdClassLog
@Service
public class AuthUsersService8_3_1_0Impl
extends AbstractVersionAdapter
implements AuthUsersService {
    @Autowired
    @Qualifier(value="authUsersValidationImpl")
    private ValidationService validationService;

    @Deprecated
    public RestApiResultVo getAllUsers(UserRoleExtendVo bean) {
        boolean page = CheckEducation.pageSize((int)bean.getPageSize());
        if (!page) {
            return RestApiResultVo.error((String)"API-CURRENCY-ERR-PAGE-NOT");
        }
        IUserController userService = (IUserController)FeignService.getService(IUserController.class);
        return userService.getAllUsers(bean);
    }

    @Deprecated
    public RestApiResultVo deleteUserInfo(UserInfoVo param) {
        if (StringUtils.isBlank((CharSequence)param.getSId())) {
            return RestApiResultVo.error((String)"API-CURRENCY-ERR-ALL-NOT");
        }
        IUserController deleteService = (IUserController)FeignService.getService(IUserController.class);
        return deleteService.deleteUserInfo(param);
    }

    @Deprecated
    public RestApiResultVo getUserInfo(UserInfoVo param) {
        if (StringUtils.isBlank((CharSequence)param.getSId())) {
            return RestApiResultVo.error((String)"API-CURRENCY-ERR-ALL-NOT");
        }
        IUserController userService = (IUserController)FeignService.getService(IUserController.class);
        RestApiResultVo ipList = userService.getUserIpList(param);
        Object ipListContent = ipList.getContent();
        RestApiResultVo macList = userService.getUserMacList(param);
        Object macListContent = macList.getContent();
        RestApiResultVo userExtends = userService.getUserExtends(param);
        Object extendsContent = userExtends.getContent();
        RestApiResultVo userExtendsValues = userService.getUserExtendsValues(param);
        Object userExtendsValuesContent = userExtendsValues.getContent();
        RestApiResultVo userRole = userService.getUserRole(param);
        Object userRoleContent = userRole.getContent();
        RestApiResultVo userRoleInfo = userService.getUserRoleInfo(param);
        Object userRoleInfoContent = userRoleInfo.getContent();
        RestApiResultVo userAuthInfo = userService.getUserAuthInfo(param);
        Object userAuthInfoContent = userAuthInfo.getContent();
        UserRoleTypeVo userRoleTypeVo = new UserRoleTypeVo();
        userRoleTypeVo.setUserId(param.getSId());
        userRoleTypeVo.setLimitCount(Integer.valueOf(100));
        RestApiResultVo userAccessResInfo = userService.getUserAccessResInfo(userRoleTypeVo);
        List userAccessResInfoContent = (List)userAccessResInfo.getContent();
        UserRoleExtendVo bean = new UserRoleExtendVo();
        bean.setUserId(param.getSId());
        bean.setUserName(param.getSName());
        bean.setSSysFlg(param.getSysFlg());
        bean.setCurrentPage(Integer.valueOf(1));
        bean.setPageSize(Integer.valueOf(10));
        RestApiResultVo allUsers = userService.getAllUsers(bean);
        Object allUsersContent = allUsers.getContent();
        UserInfo userInfo = new UserInfo(ipListContent, macListContent, extendsContent, userExtendsValuesContent, userRoleContent, userRoleInfoContent, userAuthInfoContent, (Object)userAccessResInfoContent, allUsersContent);
        RestApiResultVo restApiResultVo = RestApiResultVo.success((Object)userInfo);
        UserInfo content = (UserInfo)restApiResultVo.getContent();
        JSONArray userInfo1 = (JSONArray)content.getUserInfo();
        if (userInfo1.size() == 0) {
            return RestApiResultVo.error((String)"API-CURRENCY-ERR-INFO-NOT");
        }
        return restApiResultVo;
    }

    public RestApiResultVo insertUserInfo(UserInfosVo param) {
        param.setSysFlg(DictionaryConstant.PROPERTY_BY_ID);
        RestApiResultVo restApiResultVo = this.validationService.validation((Object)param, ValidationEnum.ADD);
        if (restApiResultVo != null) {
            return restApiResultVo;
        }
        IUserController insertService = (IUserController)FeignService.getService(IUserController.class);
        return insertService.insertUserInfo((UserInfoVo)param);
    }

    public RestApiResultVo updateUserInfo(UserInfoVo param) {
        if (!StringUtils.isEmpty((CharSequence)param.getSName())) {
            return RestApiResultVo.error((String)"API-CURRENCY-ERR-SNAME-NOT-EDIT");
        }
        param.setSysFlg(DictionaryConstant.PROPERTY_BY_ID);
        RestApiResultVo restApiResultVo = this.validationService.validation((Object)param, ValidationEnum.UPDATE);
        if (restApiResultVo != null) {
            return restApiResultVo;
        }
        IUserController updateService = (IUserController)FeignService.getService(IUserController.class);
        return updateService.updateUserInfo(param);
    }

    public RestApiResultVo iLockUser(UserInfoVo param) {
        param.setLockUserOnly(true);
        if (param.getILockType() != 0 && param.getILockType() != 1) {
            return RestApiResultVo.error((String)"API-CURRENCY-ERR-CARTYPE-NOT");
        }
        IUserController updateService = (IUserController)FeignService.getService(IUserController.class);
        return updateService.updateUserInfo(param);
    }

    public RestApiResultVo loginUser(HavePermissionVo incoming) {
        if (null == incoming.getSysId() || "".equals(incoming.getSysId())) {
            incoming.setSysId("PG");
        }
        IAuthController loginService = (IAuthController)FeignService.getService(IAuthController.class);
        return loginService.login(incoming);
    }

    public RestApiResultVo updatePassword(ResetPasswordDto resetPasswordDto) {
        RestApiResultVo restApiResultVo = this.validationService.validation((Object)resetPasswordDto, ValidationEnum.UPDATE_PASSWORD);
        if (restApiResultVo != null) {
            return restApiResultVo;
        }
        UserInfoVo userInfoVo = new UserInfoVo();
        userInfoVo.setSysFlg(DictionaryConstant.PROPERTY_BY_ID);
        userInfoVo.setNewPassword(resetPasswordDto.getNewPassword());
        userInfoVo.setSId(resetPasswordDto.getSId());
        userInfoVo.setSName(resetPasswordDto.getSName());
        IUserController userService = (IUserController)FeignService.getService(IUserController.class);
        return userService.resetPassword(userInfoVo);
    }

    public RestApiResultVo getAllUsersName(AllUserRoleVo bean) {
        UserRoleExtendVo userRoleExtendVo = new UserRoleExtendVo();
        userRoleExtendVo.setUserName(bean.getUserName());
        userRoleExtendVo.setRoleName(bean.getRoleName());
        userRoleExtendVo.setResName(bean.getResName());
        userRoleExtendVo.setAuthName(bean.getAuthName());
        userRoleExtendVo.setIsAdmin(bean.getIsAdmin());
        userRoleExtendVo.setCurrentPage(bean.getCurrentPage());
        userRoleExtendVo.setPageSize(bean.getPageSize());
        IUserController userService = (IUserController)FeignService.getService(IUserController.class);
        return userService.getAllUsers(userRoleExtendVo);
    }

    public RestApiResultVo getAllUser(AllUserRoleVo bean) {
        RestApiResultVo restApiResultVo = this.validationService.validation((Object)bean, ValidationEnum.LIST);
        if (restApiResultVo != null) {
            return restApiResultVo;
        }
        UserRoleExtendVo userRoleExtendVo = new UserRoleExtendVo();
        userRoleExtendVo.setUserName(bean.getUserName());
        userRoleExtendVo.setRoleName(bean.getRoleName());
        userRoleExtendVo.setResName(bean.getResName());
        userRoleExtendVo.setAuthName(bean.getAuthName());
        userRoleExtendVo.setIsAdmin(bean.getIsAdmin());
        userRoleExtendVo.setCurrentPage(bean.getCurrentPage());
        userRoleExtendVo.setPageSize(bean.getPageSize());
        IUserController userService = (IUserController)FeignService.getService(IUserController.class);
        return userService.getAllUsers(userRoleExtendVo);
    }

    public RestApiResultVo getUserInfo(String sId) {
        RestApiResultVo restApiResultVos = this.validationService.validation((Object)sId, ValidationEnum.INFO);
        if (restApiResultVos != null) {
            return restApiResultVos;
        }
        UserInfoVo userInfoVo = new UserInfoVo();
        userInfoVo.setSId(sId);
        IUserController userService = (IUserController)FeignService.getService(IUserController.class);
        RestApiResultVo ipList = userService.getUserIpList(userInfoVo);
        Object ipListContent = ipList.getContent();
        RestApiResultVo macList = userService.getUserMacList(userInfoVo);
        Object macListContent = macList.getContent();
        RestApiResultVo userExtends = userService.getUserExtends(userInfoVo);
        Object extendsContent = userExtends.getContent();
        RestApiResultVo userExtendsValues = userService.getUserExtendsValues(userInfoVo);
        Object userExtendsValuesContent = userExtendsValues.getContent();
        RestApiResultVo userRole = userService.getUserRole(userInfoVo);
        Object userRoleContent = userRole.getContent();
        RestApiResultVo userRoleInfo = userService.getUserRoleInfo(userInfoVo);
        Object userRoleInfoContent = userRoleInfo.getContent();
        RestApiResultVo userAuthInfo = userService.getUserAuthInfo(userInfoVo);
        Object userAuthInfoContent = userAuthInfo.getContent();
        UserRoleTypeVo userRoleTypeVo = new UserRoleTypeVo();
        userRoleTypeVo.setUserId(sId);
        RestApiResultVo userAccessResInfo = userService.getUserAccessResInfo(userRoleTypeVo);
        List userAccessResInfoContent = (List)userAccessResInfo.getContent();
        UserRoleExtendVo bean = new UserRoleExtendVo();
        bean.setUserId(sId);
        bean.setCurrentPage(Integer.valueOf(1));
        bean.setPageSize(Integer.valueOf(10));
        RestApiResultVo allUsers = userService.getAllUsers(bean);
        Object allUsersContent = allUsers.getContent();
        UserInfo userInfo = new UserInfo(ipListContent, macListContent, extendsContent, userExtendsValuesContent, userRoleContent, userRoleInfoContent, userAuthInfoContent, (Object)userAccessResInfoContent, allUsersContent);
        RestApiResultVo restApiResultVo = RestApiResultVo.success((Object)userInfo);
        UserInfo content = (UserInfo)restApiResultVo.getContent();
        JSONArray userInfo1 = (JSONArray)content.getUserInfo();
        if (userInfo1.size() == 0) {
            return RestApiResultVo.error((String)"API-CURRENCY-ERR-INFO-NOT");
        }
        return restApiResultVo;
    }

    public RestApiResultVo deleteUserInfo(String sId) {
        UserInfoVo userInfoVo = new UserInfoVo();
        userInfoVo.setSId(sId);
        IUserController deleteService = (IUserController)FeignService.getService(IUserController.class);
        return deleteService.deleteUserInfo(userInfoVo);
    }

    public RestApiResultVo generateAttrCode(AttrCodeReqVo reqVo) {
        ArrayList<String> sso = new ArrayList<String>();
        sso.add("sso");
        if (CollectionUtils.isEmpty((Collection)reqVo.getLoginType())) {
            reqVo.setLoginType(sso);
        }
        if (StringUtils.isEmpty((CharSequence)reqVo.getSysId())) {
            reqVo.setSysId("PG");
        }
        IUserController userController = (IUserController)FeignService.getService(IUserController.class);
        UserRoleExtendVo bean = new UserRoleExtendVo();
        bean.setUserName(reqVo.getUserName());
        bean.setUserId(reqVo.getUserId());
        RestApiResultVo userInfoRest = userController.getUserInfos(bean);
        if ("API-AUTH-ERR-TOKEN-EXPIRED".equals(userInfoRest.getStatusCode())) {
            return userInfoRest;
        }
        JSONArray contentArray = JSONArray.parseArray((String)userInfoRest.getContent().toString());
        if (contentArray.size() == 0 || contentArray.size() > 1) {
            return RestApiResultVo.error((String)"API-AUTH-ERR-USERNAME-NOT-EXIST");
        }
        AttrCodeReqVo vo = reqVo;
        vo.setUserId(contentArray.getJSONObject(0).getString("userId"));
        ILoginProcessController iLoginProcessController = (ILoginProcessController)FeignService.getService(ILoginProcessController.class);
        RestApiResultVo attrCodeRest = iLoginProcessController.generateAttrCode((AttrCodeVo)vo);
        if (attrCodeRest.checkSuccess()) {
            JSONObject userIdJson = new JSONObject();
            userIdJson.put("userId", (Object)vo.getUserId());
            attrCodeRest.setContent((Object)userIdJson);
        }
        return attrCodeRest;
    }
}
