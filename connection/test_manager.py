from manager import can_request_video, sockets
from unittest.mock import patch
assert not can_request_video(True,{'6400'})
assert not can_request_video(False,{'6400','6399'})
assert can_request_video(True,{'6399'})
with patch('manager.sp.check_output',return_value='0 0 192.0.2.2:6400 192.0.2.1:1111\n0 0 192.0.2.2:6399 192.0.2.10:123'):
    assert sockets('192.0.2.1')=={'6400'}
print('All four callback gate tests passed')
