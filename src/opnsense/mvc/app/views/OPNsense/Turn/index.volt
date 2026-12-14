<script>
    'use strict';

    function updateTurnStatus() {
        updateServiceControlUI('turn');
    }

    $(document).ready(function () {
        mapDataToFormUI({
            frm_turn_settings: {
                url: '/api/turn/settings/get',
                datakey: 'turn.general'
            }
        }).done(function (data) {
            formatTokenizersUI();
            $('#frm_turn_settings > section').accsort("collapse", 0);
            updateTurnStatus();
        });

        $('#save-settings').click(function () {
            saveFormToEndpoint(
                '/api/turn/settings/set',
                'frm_turn_settings',
                function () {
                    ajaxCall('/api/turn/service/reconfigure', {}, function (data, status) {
                        updateTurnStatus();
                    });
                }
            );
        });
    });
</script>

<div class="col-md-12">
    <div class="page-content-head">
        <div class="page-content-left">
            <h1>{{ lang._('STUN/TURN') }}</h1>
        </div>
        <div class="page-content-right">
            <button class="btn btn-primary" id="save-settings" type="button">
                <i class="fa fa-save fa-fw"></i>
            </button>
        </div>
    </div>

    <div class="content-box" style="padding-bottom: 1.5em;">
        {{ partial("layout_partials/base_form", ['fields': generalForm, 'id': 'frm_turn_settings']) }}
    </div>
</div>
