
../lib/libnvssdk.so:	file format elf64-x86-64

Disassembly of section .text:

000000000032753a <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)>:
  327680:      	movq	-0x68(%rbp), %rax
  327684:      	movl	0x8(%rax), %eax
  327687:      	movl	%eax, -0x20(%rbp)
  32768a:      	movq	-0x68(%rbp), %rax
  32768e:      	movl	0x11c(%rax), %eax
  327694:      	movl	%eax, -0x24(%rbp)
  327697:      	movq	-0x68(%rbp), %rax
  32769b:      	movl	0x134(%rax), %eax
  3276a1:      	movl	%eax, -0x28(%rbp)
  3276a4:      	movq	-0x68(%rbp), %rax
  3276a8:      	movl	0x138(%rax), %eax
  3276ae:      	movl	%eax, -0x2c(%rbp)
  3276b1:      	cmpl	$0x0, -0x20(%rbp)
  3276b5:      	js	0x3276c8 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x18e>
  3276b7:      	movq	-0x58(%rbp), %rax
  3276bb:      	movq	%rax, %rdi
  3276be:      	callq	0x1b95d0 <_ZN10CLS_Server10GetChanNumEv@plt>
  3276c3:      	cmpl	-0x20(%rbp), %eax
  3276c6:      	jg	0x3276cf <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x195>
  3276c8:      	movl	$0x1, %eax
  3276cd:      	jmp	0x3276d4 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x19a>
  3276cf:      	movl	$0x0, %eax
  3276d4:      	testb	%al, %al
  3276d6:      	je	0x32774f <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x215>
  3276d8:      	callq	0x19c8f0 <api_sdk_log_buf_lock@plt>
  3276dd:      	callq	0x19c050 <api_sdk_log_buf_date@plt>
  3276e2:      	movl	$0xa87, %ecx            # imm = 0xA87
  3276e7:      	leaq	0x3affa2(%rip), %rdx    # 0x6d7690 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)::__FUNCTION__>
  3276ee:      	leaq	0x3aa54b(%rip), %rsi    # 0x6d1c40 <NetClient_SendComData::__FUNCTION__+0x80>
  3276f5:      	leaq	0x3aa565(%rip), %rdi    # 0x6d1c61 <NetClient_SendComData::__FUNCTION__+0xa1>
  3276fc:      	movl	$0x0, %eax
  327701:      	callq	0x1b1d60 <api_sdk_log_buf_msg@plt>
  327706:      	movq	-0x58(%rbp), %rax
  32770a:      	movq	%rax, %rdi
  32770d:      	callq	0x1b95d0 <_ZN10CLS_Server10GetChanNumEv@plt>
  327712:      	movl	-0x20(%rbp), %edx
  327715:      	movl	%eax, (%rsp)
  327718:      	movl	$0x0, %r9d
  32771e:      	movl	%edx, %r8d
  327721:      	movl	$0xa87, %ecx            # imm = 0xA87
  327726:      	leaq	0x3aff63(%rip), %rdx    # 0x6d7690 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)::__FUNCTION__>
  32772d:      	leaq	0x3aa50c(%rip), %rsi    # 0x6d1c40 <NetClient_SendComData::__FUNCTION__+0x80>
  327734:      	leaq	0x3ab62d(%rip), %rdi    # 0x6d2d68 <NetClient_SendComData::__FUNCTION__+0x11a8>
  32773b:      	movl	$0x0, %eax
  327740:      	callq	0x1adc80 <api_sdk_err_buf_msg_unlock@plt>
  327745:      	movl	$0xfffffffd, %eax       # imm = 0xFFFFFFFD
  32774a:      	jmp	0x327ee7 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x9ad>
  32774f:      	movl	-0x2c(%rbp), %edx
  327752:      	movl	-0x28(%rbp), %ecx
  327755:      	movq	-0x58(%rbp), %rax
  327759:      	movl	%ecx, %esi
  32775b:      	movq	%rax, %rdi
  32775e:      	callq	0x1afd70 <_ZN10CLS_Server15IsSupportStreamEii@plt>
  327763:      	testl	%eax, %eax
  327765:      	sete	%al
  327768:      	testb	%al, %al
  32776a:      	je	0x3277c8 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x28e>
  32776c:      	callq	0x19c8f0 <api_sdk_log_buf_lock@plt>
  327771:      	callq	0x19c050 <api_sdk_log_buf_date@plt>
  327776:      	movl	$0xa88, %ecx            # imm = 0xA88
  32777b:      	leaq	0x3aff0e(%rip), %rdx    # 0x6d7690 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)::__FUNCTION__>
  327782:      	leaq	0x3aa4b7(%rip), %rsi    # 0x6d1c40 <NetClient_SendComData::__FUNCTION__+0x80>
  327789:      	leaq	0x3aa4d1(%rip), %rdi    # 0x6d1c61 <NetClient_SendComData::__FUNCTION__+0xa1>
  327790:      	movl	$0x0, %eax
  327795:      	callq	0x1b1d60 <api_sdk_log_buf_msg@plt>
  32779a:      	movl	$0xa88, %ecx            # imm = 0xA88
  32779f:      	leaq	0x3afeea(%rip), %rdx    # 0x6d7690 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)::__FUNCTION__>
  3277a6:      	leaq	0x3aa493(%rip), %rsi    # 0x6d1c40 <NetClient_SendComData::__FUNCTION__+0x80>
  3277ad:      	leaq	0x3aa4cc(%rip), %rdi    # 0x6d1c80 <NetClient_SendComData::__FUNCTION__+0xc0>
  3277b4:      	movl	$0x0, %eax
  3277b9:      	callq	0x1adc80 <api_sdk_err_buf_msg_unlock@plt>
  3277be:      	movl	$0xffffffdc, %eax       # imm = 0xFFFFFFDC
  3277c3:      	jmp	0x327ee7 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x9ad>
  3277c8:      	movq	-0x58(%rbp), %rax
  3277cc:      	movq	%rax, %rdi
  3277cf:      	callq	0x1b95d0 <_ZN10CLS_Server10GetChanNumEv@plt>
  3277d4:      	imull	-0x28(%rbp), %eax
  3277d8:      	movl	%eax, %edx
  3277da:      	movl	-0x20(%rbp), %eax
  3277dd:      	addl	%edx, %eax
  3277df:      	movl	%eax, -0x30(%rbp)
  3277e2:      	movq	$0x0, -0x18(%rbp)
  3277ea:      	cmpl	$0x5, -0x24(%rbp)
  3277ee:      	jle	0x327882 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x348>
  3277f4:      	movq	-0x58(%rbp), %rax
  3277f8:      	movl	0x2ee0(%rax), %eax
  3277fe:      	testl	%eax, %eax
  327800:      	je	0x32785e <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x324>
  327802:      	callq	0x19c8f0 <api_sdk_log_buf_lock@plt>
  327807:      	callq	0x19c050 <api_sdk_log_buf_date@plt>
  32780c:      	movl	$0xa8e, %ecx            # imm = 0xA8E
  327811:      	leaq	0x3afe78(%rip), %rdx    # 0x6d7690 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)::__FUNCTION__>
  327818:      	leaq	0x3aa421(%rip), %rsi    # 0x6d1c40 <NetClient_SendComData::__FUNCTION__+0x80>
  32781f:      	leaq	0x3aa43b(%rip), %rdi    # 0x6d1c61 <NetClient_SendComData::__FUNCTION__+0xa1>
  327826:      	movl	$0x0, %eax
  32782b:      	callq	0x1b1d60 <api_sdk_log_buf_msg@plt>
  327830:      	movl	$0xa8e, %ecx            # imm = 0xA8E
  327835:      	leaq	0x3afe54(%rip), %rdx    # 0x6d7690 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)::__FUNCTION__>
  32783c:      	leaq	0x3aa3fd(%rip), %rsi    # 0x6d1c40 <NetClient_SendComData::__FUNCTION__+0x80>
  327843:      	leaq	0x3abd06(%rip), %rdi    # 0x6d3550 <NetClient_SendComData::__FUNCTION__+0x1990>
  32784a:      	movl	$0x0, %eax
  32784f:      	callq	0x1adc80 <api_sdk_err_buf_msg_unlock@plt>
  327854:      	movl	$0xfffffffd, %eax       # imm = 0xFFFFFFFD
  327859:      	jmp	0x327ee7 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x9ad>
  32785e:      	movl	-0x2c(%rbp), %ecx
  327861:      	movl	-0x28(%rbp), %edx
  327864:      	movl	-0x20(%rbp), %esi
  327867:      	movq	-0x58(%rbp), %rax
  32786b:      	movl	$0x0, %r8d
  327871:      	movq	%rax, %rdi
  327874:      	callq	0x1bb5a0 <_ZN10CLS_Server10GetRtpChanEiiib@plt>
  327879:      	movq	%rax, -0x18(%rbp)
  32787d:      	jmp	0x327997 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x45d>
  327882:      	cmpl	$0x0, -0x28(%rbp)
  327886:      	js	0x32788e <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x354>
  327888:      	cmpl	$0x1, -0x28(%rbp)
  32788c:      	jle	0x3278fd <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x3c3>
  32788e:      	callq	0x19c8f0 <api_sdk_log_buf_lock@plt>
  327893:      	callq	0x19c050 <api_sdk_log_buf_date@plt>
  327898:      	movl	$0xa91, %ecx            # imm = 0xA91
  32789d:      	leaq	0x3afdec(%rip), %rdx    # 0x6d7690 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)::__FUNCTION__>
  3278a4:      	leaq	0x3aa395(%rip), %rsi    # 0x6d1c40 <NetClient_SendComData::__FUNCTION__+0x80>
  3278ab:      	leaq	0x3aa3af(%rip), %rdi    # 0x6d1c61 <NetClient_SendComData::__FUNCTION__+0xa1>
  3278b2:      	movl	$0x0, %eax
  3278b7:      	callq	0x1b1d60 <api_sdk_log_buf_msg@plt>
  3278bc:      	movl	-0x28(%rbp), %eax
  3278bf:      	movl	$0x2, (%rsp)
  3278c6:      	movl	$0x0, %r9d
  3278cc:      	movl	%eax, %r8d
  3278cf:      	movl	$0xa91, %ecx            # imm = 0xA91
  3278d4:      	leaq	0x3afdb5(%rip), %rdx    # 0x6d7690 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)::__FUNCTION__>
  3278db:      	leaq	0x3aa35e(%rip), %rsi    # 0x6d1c40 <NetClient_SendComData::__FUNCTION__+0x80>
  3278e2:      	leaq	0x3ab47f(%rip), %rdi    # 0x6d2d68 <NetClient_SendComData::__FUNCTION__+0x11a8>
  3278e9:      	movl	$0x0, %eax
  3278ee:      	callq	0x1adc80 <api_sdk_err_buf_msg_unlock@plt>
  3278f3:      	movl	$0xfffffffd, %eax       # imm = 0xFFFFFFFD
  3278f8:      	jmp	0x327ee7 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x9ad>
  3278fd:      	cmpl	$0x0, -0x24(%rbp)
  327901:      	jle	0x327909 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x3cf>
  327903:      	cmpl	$0x3, -0x24(%rbp)
  327907:      	jle	0x327978 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x43e>
  327909:      	callq	0x19c8f0 <api_sdk_log_buf_lock@plt>
  32790e:      	callq	0x19c050 <api_sdk_log_buf_date@plt>
  327913:      	movl	$0xa92, %ecx            # imm = 0xA92
  327918:      	leaq	0x3afd71(%rip), %rdx    # 0x6d7690 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)::__FUNCTION__>
  32791f:      	leaq	0x3aa31a(%rip), %rsi    # 0x6d1c40 <NetClient_SendComData::__FUNCTION__+0x80>
  327926:      	leaq	0x3aa334(%rip), %rdi    # 0x6d1c61 <NetClient_SendComData::__FUNCTION__+0xa1>
  32792d:      	movl	$0x0, %eax
  327932:      	callq	0x1b1d60 <api_sdk_log_buf_msg@plt>
  327937:      	movl	-0x24(%rbp), %eax
  32793a:      	movl	$0x4, (%rsp)
  327941:      	movl	$0x1, %r9d
  327947:      	movl	%eax, %r8d
  32794a:      	movl	$0xa92, %ecx            # imm = 0xA92
  32794f:      	leaq	0x3afd3a(%rip), %rdx    # 0x6d7690 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)::__FUNCTION__>
  327956:      	leaq	0x3aa2e3(%rip), %rsi    # 0x6d1c40 <NetClient_SendComData::__FUNCTION__+0x80>
  32795d:      	leaq	0x3ab404(%rip), %rdi    # 0x6d2d68 <NetClient_SendComData::__FUNCTION__+0x11a8>
  327964:      	movl	$0x0, %eax
  327969:      	callq	0x1adc80 <api_sdk_err_buf_msg_unlock@plt>
  32796e:      	movl	$0xfffffffd, %eax       # imm = 0xFFFFFFFD
  327973:      	jmp	0x327ee7 <CLS_Server::StartRecvVideo(unsigned int*, CLIENTINFO_EX*, CLS_BaseLayer**, int*)+0x9ad>
  327978:      	movl	-0x2c(%rbp), %ecx
  32797b:      	movl	-0x28(%rbp), %edx
  32797e:      	movl	-0x20(%rbp), %esi
  327981:      	movq	-0x58(%rbp), %rax
  327985:      	movl	$0x0, %r8d
  32798b:      	movq	%rax, %rdi
  32798e:      	callq	0x1a23c0 <_ZN10CLS_Server11GetDataChanEiiib@plt>
  327993:      	movq	%rax, -0x18(%rbp)
